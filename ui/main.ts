/**
 * @see https://v2.tauri.app/develop/calling-rust/
 */
import { invoke } from "@tauri-apps/api/core";

/** Key of the last selected team in the storage of the window. */
const TEAM_KEY = "team";

/** Time during which the result stays visible before the app hides, in milliseconds. */
const RESULT_DURATION = 900;

/** Interval between checks for a new version, in milliseconds. */
const UPDATE_INTERVAL = 6 * 60 * 60 * 1000;

/** Team of the user. */
interface Team {
  id: string;
  name: string;
}

/** Error of a command. */
interface CommandError {
  message: string;
  isSignedOut: boolean;
}

/** Finds an element of the page by its identifier. */
function find<T extends HTMLElement>(id: string): T {
  const element = document.getElementById(id);
  if (!element) {
    throw new Error(`Element ${id} is missing`);
  }
  return element as T;
}

const entry = find<HTMLFormElement>("entry");
const title = find<HTMLInputElement>("title");
const team = find<HTMLSelectElement>("team");
const submit = entry.querySelector("button") as HTMLButtonElement;
const welcome = find("welcome");
const welcomeText = find("welcome-text");
const welcomeAction = find<HTMLButtonElement>("welcome-action");
const message = find("message");
const update = find<HTMLButtonElement>("update");
const signOut = find<HTMLButtonElement>("sign-out");

/** Shows a message under the form. */
function showMessage(text: string, isError = false): void {
  message.textContent = text;
  message.classList.toggle("error", isError);
}

/** Shows a text with one action instead of the form. */
function showWelcome(
  text: string,
  label: string,
  action: () => Promise<unknown>,
): void {
  entry.hidden = true;
  welcome.hidden = false;
  welcomeText.textContent = text;
  welcomeAction.textContent = label;
  welcomeAction.onclick = () => void run(action);
}

/** Offers to sign in. */
function showSignIn(): void {
  signOut.hidden = true;
  showWelcome("Sign in to write down tasks", "Sign in", async () => {
    showMessage("Finish the sign-in in the browser");
    await invoke("sign_in");
    showMessage("");
    await refresh();
  });
}

/** Runs an action and shows its error. */
async function run(action: () => Promise<unknown>): Promise<void> {
  showMessage("");
  try {
    await action();
  } catch (cause) {
    const error = cause as CommandError;
    if (error.isSignedOut) {
      showSignIn();
    } else {
      showMessage(error.message ?? String(cause), true);
    }
  }
}

/** Fills the list of teams and keeps the selected one. */
function showTeams(teams: Team[]): void {
  const selected = team.value || localStorage.getItem(TEAM_KEY);
  team.replaceChildren(...teams.map(({ id, name }) => new Option(name, id)));
  if (teams.some(({ id }) => id === selected)) {
    team.value = selected ?? "";
  }
  welcome.hidden = true;
  entry.hidden = false;
  title.focus();
}

/**
 * Loads the teams and shows the matching view.
 *
 * - shows the form if the user has a team
 * - otherwise offers to create a team on the website
 */
async function refresh(): Promise<void> {
  const teams = await invoke<Team[]>("list_teams");
  signOut.hidden = false;
  if (teams.length > 0) {
    showTeams(teams);
  } else {
    showWelcome("Create your first team on the website", "Open Kolas", () =>
      invoke("open_website"),
    );
  }
}

entry.addEventListener("submit", (event) => {
  event.preventDefault();
  if (submit.disabled) {
    return;
  }
  void run(async () => {
    submit.disabled = true;
    try {
      const number = await invoke<number>("create_task", {
        teamId: team.value,
        title: title.value,
      });
      localStorage.setItem(TEAM_KEY, team.value);
      title.value = "";
      showMessage(`Added as task ${number}`);
    } finally {
      submit.disabled = false;
    }
    setTimeout(() => {
      if (!title.value) {
        showMessage("");
        void invoke("dismiss");
      }
    }, RESULT_DURATION);
  });
});

find("open").addEventListener("click", () => {
  void run(() => invoke("open_website", { teamId: team.value || null }));
});

update.addEventListener("click", () => {
  void run(async () => {
    showMessage("Installing the update…");
    await invoke("install_update");
  });
});

signOut.addEventListener("click", () => {
  void run(async () => {
    await invoke("sign_out");
    team.replaceChildren();
    showSignIn();
  });
});

window.addEventListener("keydown", (event) => {
  if (event.key === "Escape") {
    void invoke("dismiss");
  }
});

window.addEventListener("focus", () => {
  title.focus();
  if (welcome.hidden || signOut.hidden === false) {
    void run(refresh);
  }
});

/** Shows the update button if a new version is available. */
async function checkUpdate(): Promise<void> {
  try {
    update.hidden = !(await invoke<boolean>("has_update"));
  } catch (error) {
    console.error(error);
  }
}

setInterval(() => void checkUpdate(), UPDATE_INTERVAL);
void checkUpdate();

find("hint").textContent = (await invoke<boolean>("has_shortcut"))
  ? "⌃⌥⌘K opens this window"
  : "⌃⌥⌘K is used by another app";
void run(refresh);
