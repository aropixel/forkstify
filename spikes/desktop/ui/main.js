// The page only sends commands and prints what comes back.
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const out = document.getElementById("log");
function write(line) {
  const time = new Date().toLocaleTimeString();
  out.textContent += `${time}  ${line}\n`;
  out.scrollTop = out.scrollHeight;
}

async function call(name, args) {
  try {
    await invoke(name, args);
  } catch (e) {
    write(`✗ ${name}: ${e}`);
  }
}

listen("log", (event) => write(event.payload));

invoke("info").then((info) => {
  document.getElementById("info").textContent =
    `${info.os} · ${info.arch} · credentials ${info.credentials ? "cached" : "not yet"} · ${info.cache}`;
});

document.getElementById("phone").onclick = () => call("connect_phone");
document.getElementById("open").onclick = () => call("open_session");
document.getElementById("play").onclick = () =>
  call("play", { uri: document.getElementById("uri").value });
document.getElementById("pause").onclick = () => call("pause");
document.getElementById("resume").onclick = () => call("resume");
