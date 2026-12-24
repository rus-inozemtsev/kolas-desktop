/**
 * Prepares a page of the website for the window of the app.
 *
 * - marks the document, so that the page shows the header of the window and the actions of the app
 * - passes the focus of the window to the header
 * - installs the update with the keyboard
 *
 * @see https://v2.tauri.app/develop/calling-frontend/
 */
(() => {
  const { dataset } = document.documentElement;
  dataset.desktop = "";
  window.addEventListener("blur", () => {
    dataset.window = "inactive";
  });
  window.addEventListener("focus", () => {
    delete dataset.window;
  });
  window.addEventListener("keydown", (event) => {
    if (event.code === "KeyU" && event.metaKey && "update" in dataset) {
      event.preventDefault();
      window.location.assign("/app/desktop/update");
    }
  });
})();
