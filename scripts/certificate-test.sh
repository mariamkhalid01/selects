#!/bin/bash
# Does a self-made certificate keep the screen recording permission from one version to the next?
set -uo pipefail
W="$(cd "$(mktemp -d)" && pwd -P)"; cd "$W"; ID=app.selects.mac
TCC="/Library/Application Support/com.apple.TCC/TCC.db"
sw_vers; csrutil status
# Two throwaway certificates: ours, and somebody else's. Several recipes, to find one codesign takes.
KC="$W/test.keychain"
cat > hello.c <<'S'
int main(void) { return 0; }
S
cc -o hello hello.c
OLDLIST=$(security list-keychains -d user | tr -d '"')
recipe() { # openssl, extensions
  security delete-keychain "$KC" 2>/dev/null; rm -f "$KC"*
  security create-keychain -p x "$KC"; security unlock-keychain -p x "$KC"; security set-keychain-settings "$KC"
  security list-keychains -d user -s "$KC" $OLDLIST
  for n in ours theirs; do
    printf '[req]\ndistinguished_name=d\nx509_extensions=e\nprompt=no\n[d]\nCN=Selects test %s\n[e]\n%b' $n "$2" > $n.cnf
    $1 req -x509 -newkey rsa:2048 -nodes -days 7300 -keyout $n.key -out $n.crt -config $n.cnf 2>/dev/null
    $1 pkcs12 -export -legacy -inkey $n.key -in $n.crt -out $n.p12 -name "Selects test $n" -passout pass:x 2>/dev/null ||
      $1 pkcs12 -export -inkey $n.key -in $n.crt -out $n.p12 -name "Selects test $n" -passout pass:x
    security import $n.p12 -k "$KC" -P x -A -T /usr/bin/codesign > /dev/null
    $1 x509 -in $n.crt -noout -fingerprint -sha1 | sed 's/.*=//; s/://g' > $n.sha
  done
  security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k x "$KC" > /dev/null || echo "partition list failed"
}
FULL='basicConstraints=critical,CA:false\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=critical,codeSigning\n'
PLAIN='keyUsage=digitalSignature\nextendedKeyUsage=codeSigning\n'
ROOT='basicConstraints=critical,CA:true\nkeyUsage=critical,digitalSignature,keyCertSign\nextendedKeyUsage=critical,codeSigning\n'
GOOD=""
for tool in /usr/bin/openssl "$(command -v openssl)"; do for ext in PLAIN FULL ROOT; do for trust in no yes; do
  [ -n "$GOOD" ] && continue
  recipe "$tool" "${!ext}"
  [ $trust = yes ] && for n in ours theirs; do sudo security add-trusted-cert -d -r trustRoot -p codeSign -k /Library/Keychains/System.keychain $n.crt; done
  if out=$(codesign --force -s "$(cat ours.sha)" --keychain "$KC" hello 2>&1) && codesign -dvv hello 2>&1 | grep -q "Authority=Selects test"; then
    GOOD="$tool $ext trust=$trust"; else echo "no: $tool $ext trust=$trust: $out"; fi
done; done; done
echo "works: ${GOOD:-nothing}"; [ -n "$GOOD" ] || exit 1
# The two published versions.
for v in 0.1.1 0.1.2; do
  curl -sSLo $v.dmg "https://github.com/mariamkhalid01/selects/releases/download/v$v/Selects-Apple-silicon.dmg"
  M=$(hdiutil attach -nobrowse $v.dmg | grep -o '/Volumes/.*'); mkdir -p src/$v; ditto "$M/Selects.app" src/$v/Selects.app; hdiutil detach -quiet "$M"
done
# A tiny app under the same identifier, which only reports whether it may record the screen.
cat > probe.swift <<'S'
import CoreGraphics
import Foundation
try! (CGPreflightScreenCaptureAccess() ? "allowed" : "refused").write(toFile: CommandLine.arguments[1], atomically: true, encoding: .utf8)
S
swiftc -o probe probe.swift
for v in 0.1.1 0.1.2; do
  A=src/$v/Probe.app; mkdir -p $A/Contents/MacOS; cp probe $A/Contents/MacOS/probe
  printf '<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>%s</string><key>CFBundleExecutable</key><string>probe</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>%s</string></dict></plist>' $ID $v > $A/Contents/Info.plist
done
make() { # name, version, identity
  mkdir -p $1; for a in Selects Probe; do ditto src/$2/$a.app $1/$a.app; codesign --force --options runtime -s "$3" $1/$a.app 2>&1 | grep -v replacing; codesign --verify --deep --strict $1/$a.app || exit 1
    [ "$3" = - ] || codesign -dvv $1/$a.app 2>&1 | grep -q "Authority=Selects test" || { echo "WRONG $1 $a isn't signed with the certificate"; exit 1; }; done
}
make today-1 0.1.1 -; make today-2 0.1.2 -
make cert-1 0.1.1 "$(cat ours.sha)"; make cert-2 0.1.2 "$(cat ours.sha)"; make other-2 0.1.2 "$(cat theirs.sha)"
for n in ours theirs; do sudo security remove-trusted-cert -d $n.crt 2>/dev/null; sudo security delete-certificate -Z "$(cat $n.sha)" /Library/Keychains/System.keychain 2>/dev/null; done
security delete-keychain "$KC"; security find-identity -v -p codesigning
req() { codesign -d -r- "$1" 2>/dev/null | sed -n 's/.*designated => //p'; }
echo "== identity of Selects.app"; for n in today-1 today-2 cert-1 cert-2 other-2; do echo "$n: $(req $n/Selects.app)"; done
# What allowing Selects in System Settings stores: the identifier and the identity of that build.
allow() {
  req "$1" > r.txt; csreq -r r.txt -b r.bin
  sudo sqlite3 "$TCC" "DELETE FROM access WHERE client='$ID'; INSERT INTO access(service,client,client_type,auth_value,auth_reason,auth_version,csreq,indirect_object_identifier,flags) VALUES('kTCCServiceScreenCapture','$ID',0,2,4,1,X'$(xxd -p r.bin | tr -d '\n')','UNUSED',0);" || echo "WRONG couldn't store"
  sudo killall tccd 2>/dev/null; sleep 2
}
forget() { sudo sqlite3 "$TCC" "DELETE FROM access WHERE client='$ID'"; sudo killall tccd; sleep 2; }
probe() { rm -f out.txt; open -n "$1/Probe.app" --args "$W/out.txt"; for _ in $(seq 20); do [ -s out.txt ] && break; sleep .3; done; cat out.txt 2>/dev/null || echo "no answer"; }
LIB="$HOME/Library/Application Support/$ID/library.db"
capture() { # the real app: does its shortcut file a screenshot?
  local before after; before=$(sqlite3 "$LIB" "SELECT count(*) FROM shots" 2>/dev/null || echo 0)
  open -n "$W/$1/Selects.app"; sleep 6; osascript -e 'tell application "System Events" to key code 20 using {command down, option down}'; sleep 5
  after=$(sqlite3 "$LIB" "SELECT count(*) FROM shots" 2>/dev/null || echo 0); pkill -x selects; sleep 1
  [ "$after" -gt "$before" ] && echo "captured" || echo "nothing captured"
}
echo "== screen recording"
forget;                        echo "never allowed, cert-1: probe $(probe cert-1)"
allow today-1/Probe.app;       echo "today, allowed 0.1.1, runs 0.1.1: probe $(probe today-1)"
                               echo "today, allowed 0.1.1, runs 0.1.2: probe $(probe today-2)   (the probe binary is identical, only its version differs)"
allow cert-1/Probe.app;        echo "certificate, allowed 0.1.1, runs 0.1.1: probe $(probe cert-1)"
                               echo "certificate, allowed 0.1.1, runs 0.1.2: probe $(probe cert-2)"
                               echo "somebody else's certificate, runs 0.1.2: probe $(probe other-2)"
allow today-1/Selects.app;     echo "today, allowed 0.1.1: Selects 0.1.1 $(capture today-1)"; echo "today, allowed 0.1.1: Selects 0.1.2 $(capture today-2)"
allow cert-1/Selects.app;      echo "certificate, allowed 0.1.1: Selects 0.1.1 $(capture cert-1)"; echo "certificate, allowed 0.1.1: Selects 0.1.2 $(capture cert-2)"; echo "somebody else's certificate: Selects 0.1.2 $(capture other-2)"
echo "== first launch"; for n in today-2 cert-2; do echo "$n: $(spctl -a -vv -t exec $n/Selects.app 2>&1 | tr '\n' ' ')"; done
