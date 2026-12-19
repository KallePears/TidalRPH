const tauri = window.__TAURI__;
const $ = (id) => document.getElementById(id);

function render(song) {
  $("title").textContent = song ? song.title : "Nothing playing";
  $("artist").textContent = song ? song.artist : "";
  $("album").textContent = song ? song.album : "";
  const cover = song && song.cover;
  $("cover").hidden = !cover;
  if (cover && $("cover").src !== cover) $("cover").src = cover;
}

$("startup").addEventListener("change", async (e) => {
  const wanted = e.target.checked;
  try {
    e.target.checked = await tauri.core.invoke("set_startup", { on: wanted });
  } catch (error) {
    e.target.checked = !wanted;
    e.target.closest("label").title = `Couldn't change this: ${error}`;
  }
});

tauri.event.listen("song", (e) => render(e.payload));
tauri.core.invoke("song").then(render).catch(console.error);
tauri.core.invoke("get_startup").then((on) => ($("startup").checked = on));
