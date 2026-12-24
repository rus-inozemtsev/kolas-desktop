/**
 * Passes the focus of the window to the header of the page.
 *
 * @see https://v2.tauri.app/develop/calling-frontend/
 */
(() => {
  const { dataset } = document.documentElement;
  window.addEventListener("blur", () => {
    dataset.window = "inactive";
  });
  window.addEventListener("focus", () => {
    delete dataset.window;
  });
})();
