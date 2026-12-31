// Skips the welcome screen and sets the appearance of the library the development server has open.
const call = async (cmd, args = {}) => {
  const r = await (await fetch("http://127.0.0.1:1421", { method: "POST", body: JSON.stringify({ cmd, args }) })).json();
  if (r.error) throw new Error(r.error.message);
  return r.ok;
};
const { settings } = await call("bootstrap");
await call("save_settings", { ...settings, onboarded: true, appearance: process.argv[2] });
