//! The search language. Plain words match names, tags, apps and recognised text. `field:value`
//! and `field>number` narrow the results. Smart collections store the same strings.

use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};
use rusqlite::types::Value;

#[derive(Debug, Default)]
pub struct Compiled {
    pub clauses: Vec<String>,
    pub params: Vec<Value>,
    /// Terms that look like a filter but could not be understood.
    pub problems: Vec<String>,
}

pub fn tokenize(input: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut quoted = false;
    for c in input.chars() {
        match c {
            '"' | '“' | '”' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn compile(input: &str) -> Compiled {
    let mut c = Compiled::default();
    for token in tokenize(input) {
        let (negate, term) = match token.strip_prefix('-') {
            Some(rest) if rest.contains(':') => (true, rest),
            _ => (false, token.as_str()),
        };
        match filter(term) {
            Some(Ok((sql, params))) => {
                c.clauses.push(if negate { format!("NOT ({sql})") } else { format!("({sql})") });
                c.params.extend(params);
            }
            Some(Err(())) => c.problems.push(term.to_string()),
            None => {
                let (sql, params) = text(term);
                c.clauses.push(sql);
                c.params.extend(params);
            }
        }
    }
    c
}

fn like(v: &str) -> Value {
    let esc = v.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
    Value::Text(format!("%{esc}%"))
}

fn text(term: &str) -> (String, Vec<Value>) {
    // The trigram index needs three characters. Shorter terms scan the short columns only.
    if term.chars().count() >= 3 {
        let quoted = format!("\"{}\"", term.replace('"', "\"\""));
        ("s.id IN (SELECT rowid FROM search WHERE search MATCH ?)".into(), vec![Value::Text(quoted)])
    } else {
        (
            "(s.name LIKE ? ESCAPE '\\' OR s.app LIKE ? ESCAPE '\\' OR s.id IN (SELECT st.shot_id \
             FROM shot_tags st JOIN tags t ON t.id=st.tag_id WHERE t.name LIKE ? ESCAPE '\\'))"
                .into(),
            vec![like(term), like(term), like(term)],
        )
    }
}

type Filter = std::result::Result<(String, Vec<Value>), ()>;

/// `None` when the term is not a filter at all, so it is searched as text.
fn filter(term: &str) -> Option<Filter> {
    if let Some((w, h)) = dimensions(term) {
        return Some(Ok(("s.width=? AND s.height=?".into(), vec![w.into(), h.into()])));
    }
    let at = term.find([':', '>', '<'])?;
    let field = term[..at].to_lowercase();
    let op = &term[at..at + 1];
    let value = term[at + 1..].trim();
    if !matches!(
        field.as_str(),
        "tag" | "app" | "type" | "in" | "folder" | "is" | "width" | "height" | "size" | "date"
            | "added" | "before" | "after" | "name" | "text"
    ) {
        return None;
    }
    if value.is_empty() {
        // Still being typed: match everything rather than flashing an empty library.
        return Some(Ok(("1".into(), vec![])));
    }
    Some(match (field.as_str(), op) {
        ("tag", ":") => Ok((
            "s.id IN (SELECT st.shot_id FROM shot_tags st JOIN tags t ON t.id=st.tag_id WHERE t.name=? COLLATE NOCASE)".into(),
            vec![Value::Text(value.into())],
        )),
        ("app", ":") => Ok(("s.app LIKE ? ESCAPE '\\'".into(), vec![like(value)])),
        ("name", ":") => Ok(("s.name LIKE ? ESCAPE '\\'".into(), vec![like(value)])),
        ("text", ":") => Ok(("s.text LIKE ? ESCAPE '\\'".into(), vec![like(value)])),
        ("type", ":") => {
            let v = value.trim_start_matches('.').to_lowercase();
            let list: &[&str] = match v.as_str() {
                "jpg" | "jpeg" => &["jpg", "jpeg"],
                "tif" | "tiff" => &["tif", "tiff"],
                "heic" | "heif" => &["heic", "heif"],
                _ => return Some(Ok(("s.ext=?".into(), vec![Value::Text(v)]))),
            };
            Ok(("s.ext IN (?,?)".into(), list.iter().map(|s| Value::Text(s.to_string())).collect()))
        }
        ("in" | "folder", ":") => Ok((
            // The part of the path before the file name.
            "substr(s.path,1,length(s.path)-length(s.name)-length(s.ext)-1) LIKE ? ESCAPE '\\'".into(),
            vec![like(value)],
        )),
        ("is", ":") => match value.to_lowercase().as_str() {
            "favorite" | "favourite" | "fav" => Ok(("s.favorite=1".into(), vec![])),
            "new" | "inbox" => Ok(("s.state='inbox'".into(), vec![])),
            "kept" => Ok(("s.state='kept'".into(), vec![])),
            "expiring" => Ok(("s.expires IS NOT NULL".into(), vec![])),
            "untagged" => Ok(("s.id NOT IN (SELECT shot_id FROM shot_tags)".into(), vec![])),
            _ => Err(()),
        },
        ("width" | "height", op) => match value.trim_end_matches("px").parse::<i64>() {
            Ok(n) => Ok((format!("s.{field}{}?", sql_op(op)), vec![n.into()])),
            Err(_) => Err(()),
        },
        ("size", op) if op != ":" => match bytes(value) {
            Some(n) => Ok((format!("s.size{op}?"), vec![n.into()])),
            None => Err(()),
        },
        ("date" | "added", ":") => match range(value) {
            Some((a, b)) => {
                let col = if field == "date" { "created" } else { "added" };
                Ok((format!("s.{col}>=? AND s.{col}<?"), vec![a.into(), b.into()]))
            }
            None => Err(()),
        },
        ("before", ":") => range(value).map(|(a, _)| ("s.created<?".into(), vec![a.into()])).ok_or(()),
        ("after", ":") => range(value).map(|(_, b)| ("s.created>=?".into(), vec![b.into()])).ok_or(()),
        _ => Err(()),
    })
}

fn sql_op(op: &str) -> &str {
    if op == ":" { "=" } else { op }
}

fn dimensions(term: &str) -> Option<(i64, i64)> {
    let (w, h) = term.split_once(['x', '×'])?;
    let digits = |s: &str| (2..=5).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    (digits(w) && digits(h)).then(|| (w.parse().unwrap(), h.parse().unwrap()))
}

fn bytes(v: &str) -> Option<i64> {
    let v = v.to_lowercase();
    let split = v.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(v.len());
    let n: f64 = v[..split].parse().ok()?;
    // Finder counts in thousands, so Selects does too.
    let mul = match v[split..].trim() {
        "" | "b" => 1.0,
        "k" | "kb" => 1e3,
        "m" | "mb" => 1e6,
        "g" | "gb" => 1e9,
        _ => return None,
    };
    Some((n * mul) as i64)
}

pub fn day_start(d: NaiveDate) -> i64 {
    let midnight = d.and_hms_opt(0, 0, 0).unwrap();
    // Some time zones skip midnight when clocks change; take the first moment that exists.
    Local
        .from_local_datetime(&midnight)
        .earliest()
        .or_else(|| Local.from_local_datetime(&(midnight + Duration::hours(1))).earliest())
        .map(|t| t.timestamp())
        .unwrap_or_else(|| midnight.and_utc().timestamp())
}

/// Half-open range of unix seconds for a day, month, year or named period, in local time.
fn range(v: &str) -> Option<(i64, i64)> {
    let today = Local::now().date_naive();
    let v = v.to_lowercase();
    let span = |a: NaiveDate, b: NaiveDate| Some((day_start(a), day_start(b)));
    let tomorrow = today + Duration::days(1);
    match v.as_str() {
        "today" => return span(today, tomorrow),
        "yesterday" => return span(today - Duration::days(1), today),
        "week" => return span(today - Duration::days(6), tomorrow),
        "month" => return span(today - Duration::days(29), tomorrow),
        "year" => return span(today - Duration::days(364), tomorrow),
        _ => {}
    }
    if let Ok(d) = NaiveDate::parse_from_str(&v, "%Y-%m-%d") {
        return span(d, d.succ_opt()?);
    }
    let parts: Vec<&str> = v.split('-').collect();
    let year: i32 = parts.first()?.parse().ok()?;
    if !(1970..=9998).contains(&year) {
        return None;
    }
    match parts.len() {
        1 => span(NaiveDate::from_ymd_opt(year, 1, 1)?, NaiveDate::from_ymd_opt(year + 1, 1, 1)?),
        2 => {
            let a = NaiveDate::from_ymd_opt(year, parts[1].parse().ok()?, 1)?;
            let b = if a.month() == 12 {
                NaiveDate::from_ymd_opt(year + 1, 1, 1)?
            } else {
                NaiveDate::from_ymd_opt(year, a.month() + 1, 1)?
            };
            span(a, b)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_keep_words_together() {
        assert_eq!(tokenize(r#"tag:"to do" invoice"#), ["tag:to do", "invoice"]);
    }

    #[test]
    fn filters_and_text_are_told_apart() {
        let c = compile("invoice tag:work size>2mb 1920x1080");
        assert_eq!(c.clauses.len(), 4);
        assert!(c.problems.is_empty());
        assert!(c.params.contains(&Value::Integer(2_000_000)));
        assert!(c.params.contains(&Value::Integer(1080)));
    }

    #[test]
    fn a_colon_in_ordinary_text_is_not_a_filter() {
        let c = compile("localhost:3000 12:45");
        assert_eq!(c.clauses.len(), 2);
        assert!(c.clauses.iter().all(|s| s.contains("MATCH")));
    }

    #[test]
    fn bad_values_are_reported_not_guessed() {
        assert_eq!(compile("size>big date:someday is:nice").problems.len(), 3);
        assert_eq!(compile("date:2026-13 date:0 date:99999").problems.len(), 3);
    }

    #[test]
    fn date_ranges_cover_whole_periods() {
        let (a, b) = range("2026-12").unwrap();
        assert!((b - a) / 86400 >= 30);
        let (a, b) = range("2026-12-31").unwrap();
        assert!(((b - a) - 86400).abs() <= 3600);
        assert!(range("2024-02-30").is_none());
    }
}
