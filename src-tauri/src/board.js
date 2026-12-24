/**
 * Prepares a page of the website for the window of the app.
 *
 * - marks the document, so that the page shows the header of the window and the actions of the app
 * - passes the focus of the window to the header
 * - tells the app that the language of the page has changed
 * - installs the update with the keyboard
 *
 * @see https://v2.tauri.app/develop/calling-frontend/
 * @see https://developer.mozilla.org/en-US/docs/Web/API/MutationObserver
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
  new MutationObserver(() => {
    window.location.assign("/app/desktop/language");
  }).observe(document.documentElement, { attributeFilter: ["lang"] });
  window.addEventListener("keydown", (event) => {
    if (event.code === "KeyU" && event.metaKey && "update" in dataset) {
      event.preventDefault();
      window.location.assign("/app/desktop/update");
    }
  });
})();
