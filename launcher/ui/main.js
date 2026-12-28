// Shows what the launcher tells, and tells it what was pressed. It decides nothing.
const { core, event } = window.__TAURI__;
const at = (id) => document.getElementById(id);

let does = "wait";

// Only text ever gets onto the page, never anything that could be a part of it.
function put(element, text) {
  element.hidden = !text;
  element.textContent = text ?? "";
}

function show(view) {
  does = view.does;
  const press = at("press");
  press.textContent = view.button;
  press.disabled = does === "wait";
  press.classList.toggle("stops", does === "cancel");

  put(at("version"), view.version);
  at("who").hidden = !view.name;
  at("name").textContent = view.name ?? "";
  put(at("news"), view.news);
  at("news").disabled = !view.opens;
  put(at("offline"), view.offline);
  put(at("launcher"), view.launcher);
  at("note").textContent = view.note ?? "";
  at("note").classList.toggle("bad", view.is_bad);

  const progress = at("progress");
  progress.hidden = view.progress === null;
  const share = Math.round((view.progress ?? 0) * 100);
  progress.setAttribute("aria-valuenow", share);
  progress.firstElementChild.style.width = `${share}%`;

  const changes = at("changes");
  changes.hidden = !view.changes?.lines.length;
  if (!changes.hidden) {
    changes.querySelector("h2").textContent = `New in ${view.changes.title}`;
    const lines = view.changes.lines.map((line) => {
      const item = document.createElement("li");
      item.textContent = line;
      return item;
    });
    changes.querySelector("ul").replaceChildren(...lines);
  }
}

at("press").addEventListener("click", () => core.invoke("press", { said: does }));
at("news").addEventListener("click", () => core.invoke("messages"));
at("offline").addEventListener("click", () => core.invoke("play_offline"));
at("launcher").addEventListener("click", () => core.invoke("newer_launcher"));
at("out").addEventListener("click", () => core.invoke("sign_out"));

// First listen and then ask, so that nothing in between is missed.
event.listen("view", ({ payload }) => show(payload)).then(async () => show(await core.invoke("view")));
