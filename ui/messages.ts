/** Languages of the window. */
export type Language = "be" | "en" | "ru";

/** Codes of the errors that the commands return. */
export type ErrorCode =
  | "signedOut"
  | "signInCancelled"
  | "offline"
  | "rejected"
  | "shortcutInvalid"
  | "shortcutTaken"
  | "failed";

/** Texts that the page takes by the names in its markup. */
export interface StaticTexts {
  add: string;
  addTask: string;
  checkUpdates: string;
  chooseTeam: string;
  closeOrHide: string;
  docs: string;
  done: string;
  fromAnyWindow: string;
  installUpdate: string;
  keys: string;
  launchAtLogin: string;
  newTask: string;
  newTaskAnywhere: string;
  openBoard: string;
  settings: string;
  switchAccount: string;
  team: string;
  titleHint: string;
}

/** Texts of the window in one language. */
export interface Texts extends StaticTexts {
  added: (number: number) => string;
  addedLater: string;
  addFirst: string;
  createTeam: string;
  errors: Record<ErrorCode, string>;
  finishSignIn: string;
  firstTeam: string;
  firstTeamText: string;
  pressKeys: string;
  shortcutBusy: (shortcut: string) => string;
  shortcutReady: (shortcut: string) => string;
  signIn: string;
  signInText: string;
  signInTitle: string;
  signOut: string;
  signedIn: string;
  signedOut: string;
  teamReminder: string;
  unsent: string;
  version: (version: string) => string;
}

/** Texts in each language. */
export const messages: Record<Language, Texts> = {
  en: {
    add: "Add",
    addTask: "Add the task",
    checkUpdates: "Check for updates",
    chooseTeam: "Choose the team",
    closeOrHide: "Close or hide",
    docs: "Docs",
    done: "Done",
    fromAnyWindow: "From any window",
    installUpdate: "Install an update",
    keys: "Keys",
    launchAtLogin: "Open at login",
    newTask: "New task",
    newTaskAnywhere: "New task from any window",
    openBoard: "Open the board",
    settings: "Settings",
    switchAccount: "Sign in or sign out",
    team: "Team",
    titleHint: "What needs to be done?",
    added: (number) => `Added as task ${number}`,
    addedLater: "Saved, the board gets it later",
    addFirst: "Add or clear the task first: the app will restart",
    createTeam: "Create a team",
    errors: {
      signedOut: "Sign in first",
      signInCancelled: "Sign-in was not finished",
      offline: "No connection",
      rejected: "A task was not accepted: you are no longer in the team",
      shortcutInvalid: "Use at least two of ⌃⌥⇧⌘ with a letter or a digit",
      shortcutTaken: "Another app uses this shortcut",
      failed: "Something went wrong",
    },
    finishSignIn: "Finish the sign-in in the browser",
    firstTeam: "Create your first team",
    firstTeamText:
      "A team is a shared board with tasks and files. You can start alone.",
    pressKeys: "Press the keys",
    shortcutBusy: (shortcut) => `${shortcut} is used by another app`,
    shortcutReady: (shortcut) => `${shortcut} from any window`,
    signIn: "Sign in",
    signInText:
      "The browser is needed only for the sign-in. Your board opens here.",
    signInTitle: "Sign in to Kolas",
    signOut: "Sign out",
    signedIn: "You are signed in",
    signedOut: "You are signed out",
    teamReminder: "Choose the team and add the task",
    unsent: "Some changes have not been sent. Sign out again to lose them",
    version: (version) => `Version ${version}`,
  },
  be: {
    add: "Дадаць",
    addTask: "Дадаць задачу",
    checkUpdates: "Праверыць абнаўленні",
    chooseTeam: "Выбраць каманду",
    closeOrHide: "Закрыць або схаваць",
    docs: "Дакументацыя",
    done: "Гатова",
    fromAnyWindow: "З любога акна",
    installUpdate: "Абнавіць праграму",
    keys: "Клавішы",
    launchAtLogin: "Запускаць пры ўваходзе ў сістэму",
    newTask: "Новая задача",
    newTaskAnywhere: "Новая задача з любога акна",
    openBoard: "Адкрыць дошку",
    settings: "Налады",
    switchAccount: "Увайсці або выйсці",
    team: "Каманда",
    titleHint: "Што трэба зрабіць?",
    added: (number) => `Задача ${number} дададзена`,
    addedLater: "Захавана, на дошку трапіць пазней",
    addFirst: "Спачатку дадайце або сатрыце задачу: праграма перазапусціцца",
    createTeam: "Стварыць каманду",
    errors: {
      signedOut: "Спачатку ўвайдзіце",
      signInCancelled: "Уваход не завершаны",
      offline: "Няма сувязі",
      rejected: "Задачу не прынялі: вы больш не ў камандзе",
      shortcutInvalid: "Патрэбныя хаця б дзве з ⌃⌥⇧⌘ і літара або лічба",
      shortcutTaken: "Гэта спалучэнне занятае іншай праграмай",
      failed: "Не атрымалася",
    },
    finishSignIn: "Завяршыце ўваход у браўзеры",
    firstTeam: "Стварыце першую каманду",
    firstTeamText:
      "Каманда — гэта агульная дошка з задачамі і файламі. Пачаць можна сам-насам.",
    pressKeys: "Націсніце клавішы",
    shortcutBusy: (shortcut) => `${shortcut} занятае іншай праграмай`,
    shortcutReady: (shortcut) => `${shortcut} з любога акна`,
    signIn: "Увайсці",
    signInText: "Браўзер патрэбны толькі для ўваходу. Дошка адкрыецца тут.",
    signInTitle: "Увайдзіце ў Kolas",
    signOut: "Выйсці",
    signedIn: "Вы ўвайшлі",
    signedOut: "Вы не ўвайшлі",
    teamReminder: "Выберыце каманду і дадайце задачу",
    unsent: "Частка змен яшчэ не адпраўлена. Выйдзіце яшчэ раз, і яны знікнуць",
    version: (version) => `Версія ${version}`,
  },
  ru: {
    add: "Добавить",
    addTask: "Добавить задачу",
    checkUpdates: "Проверить обновления",
    chooseTeam: "Выбрать команду",
    closeOrHide: "Закрыть или скрыть",
    docs: "Документация",
    done: "Готово",
    fromAnyWindow: "Из любого окна",
    installUpdate: "Обновить приложение",
    keys: "Клавиши",
    launchAtLogin: "Запускать при входе в систему",
    newTask: "Новая задача",
    newTaskAnywhere: "Новая задача из любого окна",
    openBoard: "Открыть доску",
    settings: "Настройки",
    switchAccount: "Войти или выйти",
    team: "Команда",
    titleHint: "Что нужно сделать?",
    added: (number) => `Задача ${number} добавлена`,
    addedLater: "Сохранено, на доску попадёт позже",
    addFirst: "Сначала добавьте или сотрите задачу: приложение перезапустится",
    createTeam: "Создать команду",
    errors: {
      signedOut: "Сначала войдите",
      signInCancelled: "Вход не завершён",
      offline: "Нет связи",
      rejected: "Задачу не приняли: вы больше не в команде",
      shortcutInvalid: "Нужны хотя бы две из ⌃⌥⇧⌘ и буква или цифра",
      shortcutTaken: "Это сочетание занято другим приложением",
      failed: "Не получилось",
    },
    finishSignIn: "Завершите вход в браузере",
    firstTeam: "Создайте первую команду",
    firstTeamText:
      "Команда — это общая доска с задачами и файлами. Начать можно в одиночку.",
    pressKeys: "Нажмите клавиши",
    shortcutBusy: (shortcut) => `${shortcut} занято другим приложением`,
    shortcutReady: (shortcut) => `${shortcut} из любого окна`,
    signIn: "Войти",
    signInText: "Браузер нужен только для входа. Доска откроется здесь.",
    signInTitle: "Войдите в Kolas",
    signOut: "Выйти",
    signedIn: "Вы вошли",
    signedOut: "Вы не вошли",
    teamReminder: "Выберите команду и добавьте задачу",
    unsent:
      "Часть изменений ещё не отправлена. Выйдите ещё раз, и они пропадут",
    version: (version) => `Версия ${version}`,
  },
};
