/**
 * @see https://v2.tauri.app/develop/calling-rust/
 * @see https://v2.tauri.app/develop/calling-frontend/#event-system
 * @see https://v2.tauri.app/reference/javascript/api/namespacewindow/#isfullscreen
 * @see https://developer.mozilla.org/en-US/docs/Web/API/KeyboardEvent/code
 * @see https://github.com/rus-inozemtsev/plotno-updater#before-the-restart
 */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { readKind, readTeams } from "@/lib/local-data";
import { createTask } from "@/lib/task-actions";
import { toLine } from "@/lib/text";
import type { Task } from "@/lib/types";
import {
  endSession,
  followWorkspace,
  RESTART_EVENT,
  REJECTION_EVENT,
  startWorkspace,
  workspace,
} from "@/lib/workspace";
import {
  type ErrorCode,
  type Language,
  messages,
  type StaticTexts,
} from "./messages";

/** Key of the last selected team in the storage of the window. */
const TEAM_KEY = "entry-team";

/** Time during which the result stays visible before the app hides, in milliseconds. */
const RESULT_DURATION = 900;

/** Longest wait for the number of a new task, in milliseconds. */
const NUMBER_TIMEOUT = 2000;

/** State of the app. */
interface AppState {
  shortcut: string;
  isShortcutActive: boolean;
  isSignedIn: boolean;
  isLaunchedAtLogin: boolean;
  version: string;
  /** Language of the app. */
  language: Language;
}

/** Finds an element of the page by its identifier. */
function find<T extends HTMLElement>(id: string): T {
  const element = document.getElementById(id);
  if (!element) {
    throw new Error(`Element ${id} is missing`);
  }
  return element as T;
}

const home = find("home");
const entry = find<HTMLFormElement>("entry");
const title = find<HTMLInputElement>("title");
const team = find<HTMLSelectElement>("team");
const teamField = find("team-field");
const teamKeys = find("team-keys");
const initial = find("initial");
const add = find<HTMLButtonElement>("add");
const welcome = find("welcome");
const welcomeTitle = find("welcome-title");
const welcomeText = find("welcome-text");
const start = find<HTMLButtonElement>("start");
const message = find("message");
const welcomeMessage = find("welcome-message");
const hint = find("hint");
const settings = find("settings");
const settingsMessage = find("settings-message");
const shortcut = find<HTMLButtonElement>("shortcut");
const autostart = find<HTMLInputElement>("autostart");
const account = find("account");
const toggleAccount = find<HTMLButtonElement>("toggle-account");
const version = find("version");
const docs = find<HTMLButtonElement>("open-docs");
const checkUpdates = find<HTMLButtonElement>("check-updates");
const keys = find("keys");
const globalKey = find("global-key");

/** Whether the app has a session of the user. */
let isSignedIn = false;

/** Whether the user already knows that the sign-out loses the changes that have not been sent. */
let isWarned = false;

/** Texts in the language of the window. */
let texts = messages.en;

/** Shows the texts that the markup names in a language. */
function applyLanguage(language: Language): void {
  const read = (element: HTMLElement, name: string) =>
    texts[element.dataset[name] as keyof StaticTexts];
  texts = messages[language];
  document.documentElement.lang = language;
  for (const element of document.querySelectorAll<HTMLElement>("[data-text]")) {
    element.textContent = read(element, "text");
  }
  for (const element of document.querySelectorAll<HTMLElement>(
    "[data-label]",
  )) {
    element.ariaLabel = read(element, "label");
  }
  title.placeholder = read(title, "placeholder");
}

/** Shows a message in every view, of which one is visible. */
function showMessage(text: string, isError = false): void {
  for (const element of [message, welcomeMessage, settingsMessage]) {
    element.textContent = text;
    element.classList.toggle("error", isError);
  }
}

/** Moves the focus to the main control of the visible view. */
function focusView(): void {
  if (!settings.hidden) {
    shortcut.focus();
  } else if (!keys.hidden) {
    keys.querySelector<HTMLElement>(".list")?.focus();
  } else {
    (entry.hidden ? start : title).focus();
  }
}

/** Shows one view instead of the others. */
function showView(view: HTMLElement): void {
  for (const element of [home, settings, keys]) {
    element.hidden = element !== view;
  }
  showMessage("");
  focusView();
}

/** Loads the state of the app and shows it. */
async function refreshState(): Promise<AppState> {
  const state = await invoke<AppState>("get_state");
  applyLanguage(state.language);
  if (!shortcut.hasAttribute("data-recording")) {
    shortcut.textContent = state.shortcut;
  }
  globalKey.textContent = state.shortcut;
  hint.textContent = state.isShortcutActive
    ? texts.shortcutReady(state.shortcut)
    : texts.shortcutBusy(state.shortcut);
  autostart.checked = state.isLaunchedAtLogin;
  account.textContent = state.isSignedIn ? texts.signedIn : texts.signedOut;
  toggleAccount.textContent = state.isSignedIn ? texts.signOut : texts.signIn;
  version.textContent = texts.version(state.version);
  isSignedIn = state.isSignedIn;
  showTeams();
  return state;
}

/** Shows the texts of the offer to sign in or to create a team. */
function showWelcome(): void {
  welcomeTitle.textContent = isSignedIn ? texts.firstTeam : texts.signInTitle;
  welcomeText.textContent = isSignedIn ? texts.firstTeamText : texts.signInText;
  start.textContent = isSignedIn ? texts.createTeam : texts.signIn;
}

/** Shows the form, or the offer to sign in or to create a team instead of it. */
function showForm(isReady: boolean): void {
  const isChanged = entry.hidden === isReady;
  showWelcome();
  welcome.hidden = isReady;
  entry.hidden = !isReady;
  if (!home.hidden && isChanged) {
    focusView();
  }
}

/** Runs an action and shows its error. */
async function run(action: () => Promise<unknown>): Promise<void> {
  showMessage("");
  try {
    await action();
  } catch (cause) {
    const text = texts.errors[cause as ErrorCode];
    showMessage(text ?? texts.errors.failed, true);
  }
}

/** Shows the first letter of the selected team. */
function showInitial(): void {
  const name = team.selectedOptions[0]?.text.trim() ?? "";
  initial.textContent = [...name][0]?.toUpperCase() ?? "";
}

/**
 * Shows the teams on this computer and the form, or the offer to sign in or to create a team.
 *
 * - keeps the selected team, or selects the one that was used last
 */
function showTeams(): void {
  const local = workspace().getSnapshot();
  const teams =
    isSignedIn && local.account ? readTeams(local, local.account.id) : [];
  const selected = team.value || localStorage.getItem(TEAM_KEY);
  team.replaceChildren(...teams.map(({ id, name }) => new Option(name, id)));
  if (teams.some(({ id }) => id === selected)) {
    team.value = selected ?? "";
  }
  showInitial();
  teamKeys.hidden = teams.length < 2;
  teamField.hidden = teams.length === 0;
  showForm(teams.length > 0);
}

/** Receives the news from the service and shows the teams. */
async function refreshTeams(): Promise<void> {
  if (isSignedIn) {
    const result = await startWorkspace(null);
    if (result === "offline") {
      throw "offline" satisfies ErrorCode;
    }
  }
  showTeams();
}

/** Signs the user in through the browser, after which the board opens, and loads the teams. */
async function signIn(): Promise<void> {
  showMessage(texts.finishSignIn);
  await invoke("sign_in");
  await refreshState();
  showMessage("");
  await refreshTeams();
}

/** Tells whether the team is chosen. Asks to check it before the first task. */
function prepareTeam(): boolean {
  if (team.options.length > 1 && !localStorage.getItem(TEAM_KEY)) {
    localStorage.setItem(TEAM_KEY, team.value);
    showMessage(texts.teamReminder);
    return false;
  }
  return team.value !== "";
}

/** Returns the number that the service gave to a task, or nothing if the service has not received it. */
async function readNumber(
  teamId: string,
  taskId: string,
): Promise<number | undefined> {
  const timeout = new Promise((resolve) => setTimeout(resolve, NUMBER_TIMEOUT));
  await Promise.race([workspace().exchange(), timeout]);
  return readKind<Task>(workspace().getSnapshot(), teamId, "task").find(
    ({ id }) => id === taskId,
  )?.number;
}

/**
 * Creates a task from the entry field.
 *
 * - saves the task on this computer and sends it at once if there is a connection
 * - hides the app after the result, unless the user started another task
 */
async function addTask(): Promise<void> {
  const text = toLine(title.value);
  if (!text || !prepareTeam()) {
    return;
  }
  add.disabled = true;
  try {
    const taskId = createTask(team.value, {
      title: text,
      status: "todo",
      assigneeId: null,
    });
    await workspace().settle();
    localStorage.setItem(TEAM_KEY, team.value);
    title.value = "";
    const number = await readNumber(team.value, taskId);
    showMessage(number ? texts.added(number) : texts.addedLater);
  } finally {
    add.disabled = false;
  }
  setTimeout(() => {
    if (!title.value && !home.hidden) {
      showMessage("");
      void invoke("dismiss");
    }
  }, RESULT_DURATION);
}

/**
 * Signs the user out.
 *
 * - warns once if some changes have not been sent
 * - closes the board, ends the session and erases the data on this computer
 * - keeps the data and shows an error if the session is not ended
 */
async function signOut(): Promise<void> {
  if (workspace().getSnapshot().queue.length > 0 && !isWarned) {
    isWarned = true;
    showMessage(texts.unsent, true);
    return;
  }
  await invoke("close_board");
  if (await endSession()) {
    showMessage(texts.errors.failed, true);
    return;
  }
  localStorage.clear();
  await refreshState();
  showMessage(texts.signedOut);
}

/** Signs the user in or out. */
async function switchAccount(): Promise<void> {
  toggleAccount.disabled = true;
  try {
    const state = await refreshState();
    await (state.isSignedIn ? signOut() : signIn());
  } finally {
    toggleAccount.disabled = false;
  }
}

/** Turns the launch at login on or off. */
async function changeAutostart(): Promise<void> {
  try {
    await invoke("set_launch_at_login", { isEnabled: autostart.checked });
  } finally {
    await refreshState();
  }
}

/** Looks for a new version. The message in the corner shows the result. */
function checkVersion(): void {
  void run(() => invoke("plugin:plotno-updater|check"));
}

/** Starts waiting for a new global shortcut. */
function startRecording(): void {
  shortcut.toggleAttribute("data-recording", true);
  shortcut.textContent = texts.pressKeys;
  showMessage("");
}

/** Stops waiting for a new global shortcut and shows the current one. */
function stopRecording(): void {
  if (shortcut.hasAttribute("data-recording")) {
    shortcut.removeAttribute("data-recording");
    void refreshState();
  }
}

/**
 * Takes the new global shortcut from the pressed keys.
 *
 * - waits until a key that is not a modifier is pressed
 * - leaves the shortcut unchanged if the key is Escape or Tab
 * - replaces the shortcut, or shows why it is not possible
 */
async function recordShortcut(event: KeyboardEvent): Promise<void> {
  if (["Control", "Alt", "Shift", "Meta"].includes(event.key)) {
    return;
  }
  if (event.code === "Tab") {
    stopRecording();
    return;
  }
  event.preventDefault();
  if (event.code !== "Escape") {
    const keyNames = [
      event.ctrlKey && "Control",
      event.altKey && "Alt",
      event.shiftKey && "Shift",
      event.metaKey && "Super",
      event.code,
    ];
    await run(() =>
      invoke("set_shortcut", { shortcut: keyNames.filter(Boolean).join("+") }),
    );
  }
  stopRecording();
}

/** Opens the window with the board. */
function openBoard(): void {
  void run(() => invoke("open_board"));
}

/** Opens the sign-in, or the board with the form of a new team. */
function openStart(): void {
  if (isSignedIn) {
    openBoard();
  } else {
    void run(signIn);
  }
}

/** Opens the documentation in the browser. */
function openDocs(): void {
  void run(() => invoke("open_docs"));
}

/** Selects the previous or the next team. */
function moveTeam(step: number): void {
  const count = team.options.length;
  if (count > 0) {
    team.selectedIndex = (team.selectedIndex + step + count) % count;
    showInitial();
  }
}

/** Closes the open view, or hides the app if there is only the form. */
function close(): void {
  if (home.hidden) {
    showView(home);
  } else {
    void invoke("dismiss");
  }
}

/**
 * Finds the action of a key.
 *
 * - identifies a letter by its position, so that every keyboard layout works
 */
function findAction(event: KeyboardEvent): (() => void) | undefined {
  if (event.metaKey && event.shiftKey) {
    return {
      KeyL: () => void run(switchAccount),
      KeyO: openBoard,
      Slash: () => showView(keys),
    }[event.code];
  }
  if (event.metaKey) {
    return {
      Comma: () => showView(settings),
      Slash: () => showView(keys),
      KeyN: () => showView(home),
      KeyO: openBoard,
      Enter: () => home.hidden || entry.hidden || entry.requestSubmit(add),
    }[event.code];
  }
  if (event.key === "Escape") {
    return close;
  }
  if (event.target === title) {
    return {
      ArrowUp: () => moveTeam(-1),
      ArrowDown: () => moveTeam(1),
    }[event.key];
  }
  return event.key === "?" ? () => showView(keys) : undefined;
}

window.addEventListener("keydown", (event) => {
  if (event.isComposing) {
    return;
  }
  if (shortcut.hasAttribute("data-recording")) {
    void recordShortcut(event);
    return;
  }
  const action = findAction(event);
  if (action) {
    event.preventDefault();
    action();
  }
});

entry.addEventListener("submit", (event) => {
  event.preventDefault();
  if (!add.disabled) {
    void run(addTask);
  }
});

team.addEventListener("change", showInitial);
start.addEventListener("click", openStart);
find("open").addEventListener("click", openBoard);
find("open-settings").addEventListener("click", () => showView(settings));
find("open-keys").addEventListener("click", () => showView(keys));
shortcut.addEventListener("click", startRecording);
shortcut.addEventListener("blur", stopRecording);
autostart.addEventListener("change", () => void run(changeAutostart));
toggleAccount.addEventListener("click", () => void run(switchAccount));
docs.addEventListener("click", openDocs);
checkUpdates.addEventListener("click", checkVersion);

for (const button of document.querySelectorAll("[data-close]")) {
  button.addEventListener("click", close);
}

window.addEventListener("blur", () => {
  document.documentElement.dataset.window = "inactive";
});

window.addEventListener("focus", () => {
  delete document.documentElement.dataset.window;
  isWarned = false;
  void refreshState();
  if (!home.hidden) {
    focusView();
  }
  if (!add.disabled) {
    void run(refreshTeams);
  }
});

/** Marks the page while the window is in full screen. */
async function refreshFullscreen(): Promise<void> {
  document.documentElement.toggleAttribute(
    "data-fullscreen",
    await getCurrentWindow().isFullscreen(),
  );
}

window.addEventListener("resize", () => void refreshFullscreen());

/** Actions that the menu bar icon and the global shortcut request. */
const ACTIONS: Record<string, () => void> = {
  task: () => showView(home),
  settings: () => showView(settings),
};

void listen<string>("action", ({ payload }) => ACTIONS[payload]?.());

void listen("language", () => refreshState());

window.addEventListener(REJECTION_EVENT, () =>
  showMessage(texts.errors.rejected, true),
);

window.addEventListener(RESTART_EVENT, (event) => {
  const { waitUntil } = (
    event as CustomEvent<{ waitUntil: (isReady: Promise<boolean>) => void }>
  ).detail;
  const isEmpty = title.value.trim() === "";
  if (!isEmpty) {
    showMessage(texts.addFirst, true);
  }
  waitUntil(Promise.resolve(isEmpty));
});

workspace().subscribe(() => {
  if (!add.disabled) {
    showTeams();
  }
});
followWorkspace();
void run(async () => {
  await refreshState();
  await refreshTeams();
});
