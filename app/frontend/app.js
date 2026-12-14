// LauncherZapretByVoron — UI logic.
// Wires every panel/button to the Tauri commands exposed by commands.rs.
// Rust command args are camelCase on the JS side (tauri default),
// serialized structs come back in snake_case (serde default).
// UI language: Russian by default, English via the sidebar toggle (saved in localStorage).
"use strict";

(() => {
  const TAU = window.__TAURI__ || {};
  const rawInvoke =
    TAU.core && typeof TAU.core.invoke === "function" ? TAU.core.invoke.bind(TAU.core)
    : typeof TAU.invoke === "function" ? TAU.invoke
    : null;

  function invoke(cmd, args) {
    if (!rawInvoke) {
      return Promise.reject(new Error("Tauri API unavailable — start the app through LauncherZapretByVoron"));
    }
    return rawInvoke(cmd, args || {});
  }

  const $ = (id) => document.getElementById(id);
  const errText = (e) => {
    if (!e) return "unknown error";
    if (typeof e === "string") return e;
    return e.message || String(e);
  };

  // ---------------- i18n ----------------
  const I18N = {
    ru: {
      "nav.dashboard": "Панель",
      "nav.strategies": "Стратегии",
      "nav.settings": "Настройки",
      "nav.fakes": "Активные фейки",
      "nav.updates": "Обновления",
      "nav.diagnostics": "Диагностика",
      "nav.tests": "Тесты и списки",
      "btn.runAdmin": "От администратора",
      "btn.start": "Запустить",
      "btn.stop": "Остановить",
      "btn.remove": "Удалить сервис",
      "btn.refresh": "Обновить",
      "btn.checkUpdates": "Проверить обновления",
      "btn.reinstall": "Переустановить сервис (текущая стратегия)",
      "btn.tcp": "Включить TCP timestamps",
      "btn.userLists": "Создать пользовательские списки",
      "btn.saveGf": "Сохранить фильтр игр",
      "btn.saveWs": "Сохранить режим WS",
      "btn.ipsetNone": "Переключить: отключён",
      "btn.ipsetAny": "Переключить: любой",
      "btn.ipsetLoaded": "Переключить: загружен",
      "btn.ipsetUpdate": "Обновить ipset-список с GitHub",
      "btn.enable": "Включить",
      "btn.disable": "Отключить",
      "btn.runDiag": "Запустить диагностику",
      "btn.runTests": "Запустить тесты (PowerShell)",
      "btn.saveList": "Сохранить список",
      "dash.engine": "Движок",
      "dash.quick": "Быстрые действия",
      "dash.log": "Журнал",
      "kv.appVer": "версия приложения",
      "kv.engineVer": "версия движка",
      "kv.root": "корень движка",
      "kv.strategy": "текущая стратегия",
      "kv.updCheck": "автопроверка обновлений",
      "kv.gameFilter": "фильтр игр",
      "kv.ws": "YouTube WS",
      "kv.ipset": "ipset",
      "strat.title": "Стратегии",
      "strat.hint": "Разобрано из перенесённых файлов <span class=\"mono\">general*.bat</span> — те же аргументы, которые оригинальный <span class=\"mono\">service.bat</span> передаёт в <span class=\"mono\">sc create</span>.",
      "strat.thName": "Стратегия",
      "strat.thProfiles": "Профили",
      "strat.thDesyncs": "Десинхронизации",
      "strat.thPorts": "Порты",
      "strat.install": "Установить",
      "strat.run": "Запустить",
      "set.gameFilter": "Фильтр игр",
      "set.mode": "Режим",
      "set.tcpPorts": "Порты TCP",
      "set.udpPorts": "Порты UDP",
      "set.ipset": "Фильтр IPSet",
      "set.status": "Статус",
      "set.autoUpd": "Автопроверка обновлений",
      "set.state": "Состояние",
      "opt.disabled": "отключён",
      "opt.all": "TCP и UDP",
      "opt.tcp": "TCP",
      "opt.udp": "UDP",
      "fakes.title": "Активные fake-файлы",
      "fakes.hint1": "Текущий активный:",
      "fakes.hint2": "Заменённые файлы сохраняются в engine/backups/.",
      "fakes.thFile": "Файл",
      "fakes.thMatches": "Совпадения",
      "fakes.useGame": "→ Игра",
      "diag.title": "Диагностика",
      "diag.thCheck": "Проверка",
      "diag.thResult": "Результат",
      "tests.title": "Проверка конфигурации",
      "tests.userLists": "Пользовательские списки",
      "tests.file": "Файл",
      "log.ready": "готово.",
      "log.statusLoaded": "статус загружен",
      "log.refreshed": "данные обновлены",
      "log.error": "ОШИБКА",
      "log.start": "запуск",
      "log.stop": "остановка",
      "log.updated": "обновления",
      "log.diagDone": "диагностика завершена, проверок",
      "log.listsCreated": "созданы пользовательские списки",
      "pill.service": "сервис",
      "pill.winws": "winws2",
      "pill.divert": "WinDivert",
      "pill.strategy": "стратегия",
      "pill.elevAdmin": "права: администратор",
      "pill.elevUser": "права: пользователь",
      "pill.notInstalled": "не установлен",
      "pill.notPresent": "нет",
      "pill.notRunning": "не запущен",
      "pill.running": "запущен",
      "state.on": "включена",
      "state.off": "выключена",
      "upd.available": "Доступно обновление: {local} → {remote}. Страница релиза: {url}",
      "upd.uptodate": "Движок актуален (локальная {local}, удалённая {remote})",
      "upd.checking": "проверка…",
      "upd.title": "Проверка обновлений",
      "upd.localVer": "локальная версия движка",
      "upd.remoteVer": "последняя версия",
      "upd.ipsetCard": "IPSet-список",
      "upd.ipsetStatus": "статус",
      "upd.ipsetHint": "Список IP-адресов загружается из репозитория zapret-discord-youtube.",
      "upd.hostsCard": "Файл hosts",
      "upd.hostsHint": "Проверка системного hosts-файла на подозрительные записи.",
      "btn.checkHosts": "Проверить hosts",
      "start.noService": "Сервис zapret не установлен. Откройте вкладку «Стратегии», выберите стратегию и нажмите «Установить».",
      "stop.nothing": "Обход не запущен и служба не установлена — останавливать нечего.",
      "gf.notCreated": "файл game_filter.enabled ещё не создан — будет создан при сохранении",
      "gf.invalid": "внимание: неверный диапазон портов в сохранённом файле",
      "ws.noProfile": "(профиль не собран — YouTube WS отключён)",
      "tests.running": "выполняется…",
      "confirm.remove": "Удалить сервис zapret, завершить winws2.exe и очистить WinDivert?",
      "confirm.install": "Установить сервис со стратегией «{name}»?\nТребуется запуск от администратора.",
      "confirm.reinstall": "Переустановить сервис со стратегией «{name}»?",
      // --- simple mode ---
      "mode.simple": "Простой",
      "mode.expert": "Экспертный",
      "simple.on": "Обход работает",
      "simple.off": "Обход выключен",
      "simple.onSub": "Заблокированные сайты и сервисы доступны",
      "simple.offSub": "Нажмите кнопку, чтобы включить обход",
      "simple.power.on": "Выключить обход",
      "simple.power.off": "Включить обход",
      "simple.strategy": "Стратегия",
      "simple.defaultStrat": "Стандартная (рекомендуется)",
      "simple.helpText": "Не открываются YouTube, Discord или другие сайты? ",
      "simple.helpLink": "Проверить настройки",
      "simple.checking": "Проверяю…",
      "simple.allOk": "Проблем не найдено — обход должен работать.",
      "simple.issuesFound": "Возможные проблемы:",
      "simple.starting": "Включаю обход…",
      "simple.stopping": "Выключаю обход…",
      "simple.startFailed": "Не удалось включить обход:",
      "simple.noStrategies": "Список стратегий пуст — переустановите программу.",
      "simple.applying": "Применяю стратегию…",
      "simple.checkIssues": "Проверка нашла отклонения. Чаще всего помогает смена стратегии.",
      "simple.fixBtn": "Сменить стратегию",
    },
    en: {
      "nav.dashboard": "Dashboard",
      "nav.strategies": "Strategies",
      "nav.settings": "Settings",
      "nav.fakes": "Active fakes",
      "nav.updates": "Updates",
      "nav.diagnostics": "Diagnostics",
      "nav.tests": "Tests & lists",
      "btn.runAdmin": "Run as admin",
      "btn.start": "Start",
      "btn.stop": "Stop",
      "btn.remove": "Remove service",
      "btn.refresh": "Refresh",
      "btn.checkUpdates": "Check for updates",
      "btn.reinstall": "Reinstall service (current strategy)",
      "btn.tcp": "Enable TCP timestamps",
      "btn.userLists": "Create user lists",
      "btn.saveGf": "Save game filter",
      "btn.saveWs": "Save WS mode",
      "btn.ipsetNone": "Switch to none",
      "btn.ipsetAny": "Switch to any",
      "btn.ipsetLoaded": "Switch to loaded",
      "btn.ipsetUpdate": "Update ipset list from GitHub",
      "btn.enable": "Enable",
      "btn.disable": "Disable",
      "btn.runDiag": "Run diagnostics",
      "btn.runTests": "Run tests (PowerShell)",
      "btn.saveList": "Save list",
      "dash.engine": "Engine",
      "dash.quick": "Quick actions",
      "dash.log": "Log",
      "kv.appVer": "app version",
      "kv.engineVer": "engine version",
      "kv.root": "engine root",
      "kv.strategy": "current strategy",
      "kv.updCheck": "update check",
      "kv.gameFilter": "game filter",
      "kv.ws": "youtube ws",
      "kv.ipset": "ipset",
      "strat.title": "Strategies",
      "strat.hint": "Parsed from the ported <span class=\"mono\">general*.bat</span> files — same arguments the original <span class=\"mono\">service.bat</span> would send to <span class=\"mono\">sc create</span>.",
      "strat.thName": "Strategy",
      "strat.thProfiles": "Profiles",
      "strat.thDesyncs": "Desyncs",
      "strat.thPorts": "Ports",
      "strat.install": "Install",
      "strat.run": "Run",
      "set.gameFilter": "Game filter",
      "set.mode": "Mode",
      "set.tcpPorts": "TCP ports",
      "set.udpPorts": "UDP ports",
      "set.ipset": "IPSet filter",
      "set.status": "status",
      "set.autoUpd": "Auto-update check",
      "set.state": "state",
      "opt.disabled": "disabled",
      "opt.all": "TCP and UDP",
      "opt.tcp": "TCP",
      "opt.udp": "UDP",
      "fakes.title": "Active fake files",
      "fakes.hint1": "Current active:",
      "fakes.hint2": "Replaced files are backed up in engine/backups/.",
      "fakes.thFile": "File",
      "fakes.thMatches": "Matches",
      "fakes.useGame": "→ Game",
      "diag.title": "Diagnostics",
      "diag.thCheck": "Check",
      "diag.thResult": "Result",
      "tests.title": "Configuration tests",
      "tests.userLists": "User lists",
      "tests.file": "File",
      "log.ready": "ready.",
      "log.statusLoaded": "status loaded",
      "log.refreshed": "refreshed",
      "log.error": "ERROR",
      "log.start": "start",
      "log.stop": "stop",
      "log.updated": "updates",
      "log.diagDone": "diagnostics finished, checks",
      "log.listsCreated": "created user lists",
      "pill.service": "service",
      "pill.winws": "winws2",
      "pill.divert": "WinDivert",
      "pill.strategy": "strategy",
      "pill.elevAdmin": "elevation: admin",
      "pill.elevUser": "elevation: user",
      "pill.notInstalled": "not installed",
      "pill.notPresent": "not present",
      "pill.notRunning": "not running",
      "pill.running": "running",
      "state.on": "enabled",
      "state.off": "disabled",
      "upd.available": "Update available: {local} → {remote}. Release page: {url}",
      "upd.uptodate": "Engine is up to date (local {local}, remote {remote})",
      "upd.checking": "checking…",
      "upd.title": "Update check",
      "upd.localVer": "local engine version",
      "upd.remoteVer": "latest version",
      "upd.ipsetCard": "IPSet list",
      "upd.ipsetStatus": "status",
      "upd.ipsetHint": "The IP list is downloaded from the zapret-discord-youtube repository.",
      "upd.hostsCard": "hosts file",
      "upd.hostsHint": "Check the system hosts file for suspicious records.",
      "btn.checkHosts": "Check hosts",
      "start.noService": "The zapret service is not installed. Open the Strategies tab, pick a strategy and click Install.",
      "stop.nothing": "No bypass is running and no service is installed — nothing to stop.",
      "gf.notCreated": "game_filter.enabled does not exist yet — it will be created on save",
      "gf.invalid": "warning: invalid port range in the saved file",
      "ws.noProfile": "(no profile — YouTube WS disabled)",
      "tests.running": "running…",
      "confirm.remove": "Remove the zapret service, kill winws2 and clean WinDivert?",
      "confirm.install": "Install service with strategy '{name}'?\nAdministrator rights required.",
      "confirm.reinstall": "Reinstall the service with strategy '{name}'?",
      // --- simple mode ---
      "mode.simple": "Simple",
      "mode.expert": "Expert",
      "simple.on": "Bypass is on",
      "simple.off": "Bypass is off",
      "simple.onSub": "Blocked sites and services are accessible",
      "simple.offSub": "Press the button to turn the bypass on",
      "simple.power.on": "Turn bypass off",
      "simple.power.off": "Turn bypass on",
      "simple.strategy": "Strategy",
      "simple.defaultStrat": "Standard (recommended)",
      "simple.helpText": "YouTube, Discord or other sites not opening? ",
      "simple.helpLink": "Check settings",
      "simple.checking": "Checking…",
      "simple.allOk": "No problems found — the bypass should work.",
      "simple.issuesFound": "Possible problems:",
      "simple.starting": "Turning the bypass on…",
      "simple.stopping": "Turning the bypass off…",
      "simple.startFailed": "Failed to turn the bypass on:",
      "simple.noStrategies": "Strategy list is empty — please reinstall the app.",
      "simple.applying": "Applying strategy…",
      "simple.checkIssues": "The check found issues. Changing the strategy usually helps.",
      "simple.fixBtn": "Change strategy",
    },
  };

  let lang = "ru";
  try {
    const saved = localStorage.getItem("lzv-lang");
    if (saved === "ru" || saved === "en") lang = saved;
  } catch { /* storage unavailable — keep default */ }

  function t(key, vars) {
    let s = (I18N[lang] && I18N[lang][key]) || I18N.en[key] || key;
    if (vars) for (const [k, v] of Object.entries(vars)) s = s.split(`{${k}}`).join(v);
    return s;
  }

  // ---------------- log ----------------
  function log(msg) {
    const el = $("log");
    const time = new Date().toLocaleTimeString();
    el.textContent += `\n[${time}] ${msg}`;
    el.scrollTop = el.scrollHeight;
  }
  const logError = (e) => log(`${t("log.error")}: ${errText(e)}`);
  // Inline feedback for the strategies panel — the journal lives on the
  // dashboard, so results and errors must also appear next to the table.
  function stratStatus(msg, isError, isWarn) {
    const el = $("stratStatus");
    if (!el) return;
    el.textContent = msg;
    el.style.color = isWarn ? "var(--warn)" : (isError ? "var(--fail)" : "var(--ok)");
  }

  // ---------------- nav ----------------
  document.querySelectorAll(".nav-item").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".nav-item").forEach((b) => b.classList.toggle("active", b === btn));
      document.querySelectorAll(".panel").forEach((p) =>
        p.classList.toggle("active", p.id === `panel-${btn.dataset.panel}`)
      );
      if (btn.dataset.panel === "strategies") loadStrategies().catch(logError);
      if (btn.dataset.panel === "fakes") loadFakes().catch(logError);
    });
  });

  // ---------------- language ----------------
  function applyLang() {
    document.documentElement.lang = lang;
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
    document.querySelectorAll("[data-i18n-html]").forEach((el) => {
      el.innerHTML = t(el.dataset.i18nHtml);
    });
    $("btnLang").textContent = lang === "ru" ? "EN" : "RU";
    if (lastStatus) renderStatus(lastStatus);
    loadStrategies().catch(() => {});
    loadFakes().catch(() => {});
  }

  $("btnLang").addEventListener("click", () => {
    lang = lang === "ru" ? "en" : "ru";
    try { localStorage.setItem("lzv-lang", lang); } catch { /* ignore */ }
    applyLang();
  });

  // ---------------- UI mode (simple / expert) ----------------
  // "simple" is the default for non-technical users: one screen with a big
  // on/off button and nothing else. "expert" exposes every advanced panel.
  // The body class is already set by the inline script in index.html (no flash);
  // here we just keep the switch in sync and persist the choice.
  let mode = "simple";
  try { if (localStorage.getItem("lzv-mode") === "expert") mode = "expert"; } catch { /* ignore */ }

  function setMode(m, animate) {
    const next = m === "expert" ? "expert" : "simple";
    const changed = next !== mode;
    mode = next;
    try { localStorage.setItem("lzv-mode", mode); } catch { /* ignore */ }
    document.body.className =
      (mode === "expert" ? "mode-expert" : "mode-simple") + (animate && changed ? " mode-anim" : "");
    document.querySelectorAll("#modeSwitch button").forEach((b) =>
      b.classList.toggle("active", b.dataset.mode === mode)
    );
    if (animate && changed) {
      setTimeout(() => document.body.classList.remove("mode-anim"), 350);
    }
  }

  document.querySelectorAll("#modeSwitch button").forEach((b) =>
    b.addEventListener("click", () => setMode(b.dataset.mode, true))
  );

  // ---------------- status ----------------
  let lastStatus = null;
  let strategies = [];

  const SVC_STATES = { 1: "STOPPED", 2: "START_PENDING", 3: "STOP_PENDING", 4: "RUNNING" };
  const WS_MODES = ["disabled", "ws-fake", "ws-disorder", "ws-disorder2"];

  function pill(el, text, cls) {
    el.textContent = text;
    el.classList.remove("ok", "warn", "fail");
    if (cls) el.classList.add(cls);
  }

  function fillWsSelect(current) {
    const sel = $("wsMode");
    if (sel.options.length === 0) {
      for (const m of WS_MODES) {
        const o = document.createElement("option");
        o.value = m;
        o.textContent = m;
        sel.appendChild(o);
      }
    }
    sel.value = WS_MODES.includes(current) ? current : "disabled";
  }

  function renderStatus(s) {
    lastStatus = s;
    const st = s.settings;

    const installed = s.service_state != null;
    const svcName = installed ? s.service_state_name : t("pill.notInstalled");
    pill(
      $("pillService"),
      `${t("pill.service")}: ${svcName}`,
      svcName === "RUNNING" ? "ok" : (s.service_state === 2 || s.service_state === 3 ? "warn" : null)
    );
    pill(
      $("pillWinws"),
      `${t("pill.winws")}: ${s.winws_running ? t("pill.running") : t("pill.notRunning")}`,
      s.winws_running ? "ok" : null
    );
    const wd = s.windivert_state == null ? t("pill.notPresent") : (SVC_STATES[s.windivert_state] || "unknown");
    pill($("pillDivert"), `${t("pill.divert")}: ${wd}`, s.windivert_state === 4 ? "ok" : null);
    pill($("pillStrategy"), `${t("pill.strategy")}: ${s.current_strategy || "—"}`, s.current_strategy ? "ok" : null);

    $("appVersion").textContent = st.app_version;
    $("dAppVer").textContent = st.app_version;
    $("dEngineVer").textContent = st.engine_version;
    $("updLocal").textContent = st.engine_version;
    $("updIpsetStatus").textContent = `${st.ipset_status} (${st.ipset_lines})`;
    $("dRoot").textContent = st.engine_root;
    $("dStrategy").textContent = st.current_strategy || "—";
    $("dUpdates").textContent = st.check_updates_enabled ? t("state.on") : t("state.off");
    $("dGameFilter").textContent = `${st.game_filter.mode} · tcp ${st.game_filter.tcp} · udp ${st.game_filter.udp}`;
    $("dWs").textContent = st.youtube_ws_mode;
    $("dIpset").textContent = `${st.ipset_status} (${st.ipset_lines})`;
    pill($("elevPill"), st.elevated ? t("pill.elevAdmin") : t("pill.elevUser"), st.elevated ? "ok" : "warn");

    // settings form
    $("gfMode").value = st.game_filter.mode;
    $("gfTcp").value = st.game_filter.tcp;
    $("gfUdp").value = st.game_filter.udp;
    $("gfHint").textContent = st.game_filter_file_present
      ? (st.game_filter_valid ? "" : t("gf.invalid"))
      : t("gf.notCreated");
    fillWsSelect(st.youtube_ws_mode);
    $("wsProfile").textContent = st.youtube_ws_profile || t("ws.noProfile");
    $("ipsetStatus").textContent = `${st.ipset_status} (${st.ipset_lines})`;
    $("cuState").textContent = st.check_updates_enabled ? t("state.on") : t("state.off");

    // simple mode: one big status + power button driven by winws2 state
    const dot = $("simpleDot");
    if (dot) {
      const on = !!s.winws_running;
      dot.classList.toggle("on", on);
      $("simpleTitle").textContent = on ? t("simple.on") : t("simple.off");
      $("simpleSub").textContent = on ? t("simple.onSub") : t("simple.offSub");
      const pw = $("btnPower");
      if (pw && pw.dataset.state !== "busy") pw.dataset.state = on ? "on" : "off";
      const cap = $("btnPowerCaption");
      if (cap) cap.textContent = on ? t("simple.power.on") : t("simple.power.off");
    }
  }

  async function refresh() {
    renderStatus(await invoke("get_status"));
  }

  // ---------------- helpers ----------------
  async function withBtn(btn, fn) {
    if (!btn || btn.disabled) return;
    btn.disabled = true;
    try {
      await fn();
    } catch (e) {
      logError(e);
    } finally {
      btn.disabled = false;
    }
  }

  // drive the circular power button's busy (spinner) state
  function setPowerBusy(busy) {
    const pw = $("btnPower");
    if (!pw) return;
    if (busy) pw.dataset.state = "busy";
    else pw.dataset.state = lastStatus && lastStatus.winws_running ? "on" : "off";
  }

  function cell(text, cls) {
    const td = document.createElement("td");
    td.textContent = text;
    if (cls) td.className = cls;
    return td;
  }

  function button(label, cls) {
    const b = document.createElement("button");
    b.textContent = label;
    b.className = cls || "btn small";
    return b;
  }

  // ---------------- topbar ----------------
  $("btnRefresh").addEventListener("click", () =>
    withBtn($("btnRefresh"), async () => {
      await refresh();
      await Promise.all([loadStrategies(), loadFakes()]);
      log(t("log.refreshed"));
    })
  );

  $("btnStart").addEventListener("click", () =>
    withBtn($("btnStart"), async () => {
      // Without an installed service there is nothing to start — point the
      // user at the strategies tab instead of showing a raw sc.exe error. The
      // message goes to the journal AND to the strategies status line, so it is
      // visible no matter which tab the user is on (the tab switch below makes
      // the status line visible even from the dashboard).
      if (!lastStatus || lastStatus.service_state == null) {
        stratStatus(t("start.noService"), true);
        log(t("start.noService"));
        const navBtn = document.querySelector('.nav-item[data-panel="strategies"]');
        if (navBtn) navBtn.click();
        return;
      }
      log(`${t("log.start")}: ${((await invoke("start_service")) || "ok")}`);
      await refresh();
    })
  );

  $("btnStop").addEventListener("click", () =>
    withBtn($("btnStop"), async () => {
      // Nothing is running: don't call net stop (it fails with the cryptic
      // error 2185 when no service exists) — show a clear message instead.
      const svcInstalled = lastStatus && lastStatus.service_state != null;
      const winwsRunning = lastStatus && lastStatus.winws_running;
      if (!svcInstalled && !winwsRunning) {
        stratStatus(t("stop.nothing"), false, true);
        log(t("stop.nothing"));
        return;
      }
      log(`${t("log.stop")}: ${((await invoke("stop_service")) || "ok")}`);
      await refresh();
    })
  );

  $("btnRemove").addEventListener("click", () =>
    withBtn($("btnRemove"), async () => {
      if (!confirm(t("confirm.remove"))) return;
      log(await invoke("remove_service"));
      await refresh();
    })
  );

  $("btnElevate").addEventListener("click", () =>
    withBtn($("btnElevate"), async () => {
      log(await invoke("relaunch_elevated"));
    })
  );

  // ---------------- simple mode ----------------
  function setSimpleFeedback(msg, isError) {
    const el = $("simpleFeedback");
    if (!el) return;
    el.textContent = msg || "";
    el.style.color = isError ? "var(--fail)" : "var(--warn)";
  }

  // remember the strategy chosen in simple mode; if the bypass is already
  // running, apply the new strategy on the fly (stop + start with it)
  $("simpleStrategy").addEventListener("change", () => {
    try { localStorage.setItem("lzv-strategy", $("simpleStrategy").value); } catch { /* ignore */ }
    if (lastStatus && lastStatus.winws_running) applyStrategyNow($("simpleStrategy").value);
  });

  function showFixBtn() { const b = $("simpleActions"); if (b) b.hidden = false; }
  function hideFixBtn() { const b = $("simpleActions"); if (b) b.hidden = true; }

  function nextStrategyFile() {
    const sel = $("simpleStrategy");
    const files = Array.from(sel.options).map((o) => o.value);
    if (!files.length) return sel.value;
    const i = files.indexOf(sel.value);
    return files[(i + 1) % files.length];
  }

  // restart the bypass with the given strategy (on-the-fly strategy switch)
  async function applyStrategyNow(file) {
    if (!file) return;
    hideFixBtn();
    setPowerBusy(true);
    setSimpleFeedback(t("simple.applying"));
    try {
      if (lastStatus && lastStatus.winws_running) await invoke("stop_service");
      const r = await invoke("run_strategy_standalone", { strategyFile: file });
      setSimpleFeedback("");
      log(r);
    } catch (e) {
      setSimpleFeedback(`${t("simple.startFailed")} ${errText(e)}`, true);
      logError(e);
    }
    setPowerBusy(false);
    await refresh();
  }

  // big power button: turn the bypass on (standalone run) or off (kill winws2)
  $("btnPower").addEventListener("click", () =>
    withBtn($("btnPower"), async () => {
      setPowerBusy(true);
      const on = !!(lastStatus && lastStatus.winws_running);
      if (on) {
        setSimpleFeedback(t("simple.stopping"));
        try {
          const r = await invoke("stop_service");
          setSimpleFeedback("");
          log(`${t("log.stop")}: ${r}`);
        } catch (e) {
          setSimpleFeedback(errText(e), true);
          logError(e);
        }
      } else {
        const file = $("simpleStrategy").value;
        if (!file) { setSimpleFeedback(t("simple.noStrategies"), true); return; }
        setSimpleFeedback(t("simple.starting"));
        try {
          const r = await invoke("run_strategy_standalone", { strategyFile: file });
          setSimpleFeedback("");
          log(r);
        } catch (e) {
          setSimpleFeedback(`${t("simple.startFailed")} ${errText(e)}`, true);
          logError(e);
        }
      }
      setPowerBusy(false);
      await refresh();
    })
  );

  // "change strategy" suggestion shown after a check found issues
  $("simpleFixBtn").addEventListener("click", () => {
    const next = nextStrategyFile();
    $("simpleStrategy").value = next;
    try { localStorage.setItem("lzv-strategy", next); } catch { /* ignore */ }
    applyStrategyNow(next);
  });

  // "check settings" link: friendly summary (no jargon) + suggest a strategy change
  $("linkSimpleDiag").addEventListener("click", (ev) => {
    ev.preventDefault();
    (async () => {
      setSimpleFeedback(t("simple.checking"));
      hideFixBtn();
      try {
        const checks = await invoke("run_diagnostics");
        const bad = checks.filter((c) => c.status !== "ok");
        if (!bad.length) {
          setSimpleFeedback("✓ " + t("simple.allOk"));
        } else {
          setSimpleFeedback(t("simple.checkIssues"), true);
          showFixBtn();
        }
      } catch (e) {
        setSimpleFeedback(errText(e), true);
      }
    })();
  });

  // frameless titlebar window controls (min / max-restore / close)
  $("btnMin").addEventListener("click", () => { invoke("window_minimize"); });
  $("btnMax").addEventListener("click", () => { invoke("window_toggle_maximize"); });
  $("btnClose").addEventListener("click", () => { invoke("window_close"); });

  // native window dragging for the frameless titlebar
  (function () {
    const tb = document.querySelector(".tb-drag") || document.querySelector(".titlebar");
    if (!tb) return;
    tb.addEventListener("mousedown", (e) => {
      if (e.button !== 0) return;
      if (e.target.closest(".winbtn")) return;
      invoke("window_start_drag");
    });
  })();

  // ---------------- dashboard ----------------
  $("btnCheckUpdates").addEventListener("click", () =>
    withBtn($("btnCheckUpdates"), async () => {
      const r = await invoke("check_updates");
      $("updateHint").textContent = r.update_available
        ? t("upd.available", { local: r.local, remote: r.remote, url: r.release_page })
        : t("upd.uptodate", { local: r.local, remote: r.remote });
      log(`${t("log.updated")}: ${r.local} → ${r.remote}, available: ${r.update_available}`);
    })
  );

  // ---------------- updates panel ----------------
  $("btnUpdCheck").addEventListener("click", () =>
    withBtn($("btnUpdCheck"), async () => {
      $("updHint").textContent = t("upd.checking");
      try {
        const r = await invoke("check_updates");
        $("updLocal").textContent = r.local;
        $("updRemote").textContent = r.remote;
        $("updHint").textContent = r.update_available
          ? t("upd.available", { local: r.local, remote: r.remote, url: r.release_page })
          : t("upd.uptodate", { local: r.local, remote: r.remote });
        $("updLinks").textContent = `release: ${r.release_page}\ndownload: ${r.download_page}`;
      } catch (e) {
        $("updHint").textContent = errText(e);
        logError(e);
      }
    })
  );

  $("btnUpdIpset").addEventListener("click", () =>
    withBtn($("btnUpdIpset"), async () => {
      log(await invoke("update_ipset"));
      await refresh();
    })
  );

  $("btnUpdHosts").addEventListener("click", () =>
    withBtn($("btnUpdHosts"), async () => {
      $("updHostsOut").textContent = t("upd.checking");
      try {
        $("updHostsOut").textContent = await invoke("check_hosts");
      } catch (e) {
        $("updHostsOut").textContent = errText(e);
      }
    })
  );

  $("btnReinstall").addEventListener("click", () =>
    withBtn($("btnReinstall"), async () => {
      if (!lastStatus) throw new Error("status not loaded yet");
      const name = lastStatus.current_strategy;
      if (!name) throw new Error(lang === "ru" ? "нет текущей стратегии — установите её на вкладке «Стратегии»" : "no current strategy — install one from the Strategies panel");
      let s = strategies.find((x) => x.name === name);
      if (!s) s = (await loadStrategies()).find((x) => x.name === name);
      if (!s) throw new Error(`strategy file for '${name}' not found`);
      if (!confirm(t("confirm.reinstall", { name: s.name }))) return;
      log(await invoke("install_service", { strategyFile: s.file }));
      await refresh();
    })
  );

  $("btnTcp").addEventListener("click", () =>
    withBtn($("btnTcp"), async () => {
      log(await invoke("enable_tcp_timestamps"));
    })
  );

  $("btnUserLists").addEventListener("click", () =>
    withBtn($("btnUserLists"), async () => {
      const created = await invoke("ensure_user_lists");
      log(created.length ? `${t("log.listsCreated")}: ${created.join(", ")}` : (lang === "ru" ? "пользовательские списки уже существуют" : "user lists already exist"));
    })
  );

  // ---------------- strategies ----------------
  async function loadStrategies() {
    const list = await invoke("list_strategies");
    strategies = list;
    $("strCount").textContent = String(list.length);

    // simple-mode strategy picker — default to "general" (Standard), remember the choice
    const ssel = $("simpleStrategy");
    if (ssel) {
      let prev = ssel.value;
      if (!prev) { try { prev = localStorage.getItem("lzv-strategy") || ""; } catch { /* ignore */ } }
      ssel.textContent = "";
      list.forEach((s) => {
        const o = document.createElement("option");
        o.value = s.file;
        o.textContent = s.name === "general" ? t("simple.defaultStrat") : s.name;
        ssel.appendChild(o);
      });
      let preferred = prev;
      if (!list.some((x) => x.file === preferred)) {
        const gen = list.find((x) => x.name === "general");
        preferred = gen ? gen.file : (list[0] ? list[0].file : "");
      }
      ssel.value = preferred;
    }

    const tbody = document.querySelector("#strategies tbody");
    tbody.textContent = "";
    list.forEach((s, i) => {
      const tr = document.createElement("tr");
      tr.appendChild(cell(String(i + 1)));

      const tdName = document.createElement("td");
      const b = document.createElement("b");
      b.textContent = s.name;
      tdName.appendChild(b);
      const file = document.createElement("div");
      file.className = "hint";
      file.textContent = s.file;
      tdName.appendChild(file);
      tr.appendChild(tdName);

      tr.appendChild(cell(s.profiles.length ? s.profiles.join(", ") : "—"));
      tr.appendChild(cell(String(s.desync_count)));
      tr.appendChild(cell(`tcp ${s.tcp_out || "—"} · udp ${s.udp_out || "—"}`));

      const tdAct = document.createElement("td");
      tdAct.className = "act";
      const btnInstall = button(t("strat.install"), "btn small primary");
      btnInstall.addEventListener("click", () =>
        withBtn(btnInstall, async () => {
          if (!confirm(t("confirm.install", { name: s.name }))) return;
          try {
            const res = await invoke("install_service", { strategyFile: s.file });
            stratStatus(res, false);
            log(res);
          } catch (e) {
            stratStatus(errText(e), true);
            logError(e);
          }
          await refresh();
        })
      );
      const btnRun = button(t("strat.run"), "btn small");
      btnRun.addEventListener("click", () =>
        withBtn(btnRun, async () => {
          try {
            const res = await invoke("run_strategy_standalone", { strategyFile: s.file });
            stratStatus(res, false);
            log(res);
          } catch (e) {
            stratStatus(errText(e), true);
            logError(e);
          }
          await refresh();
        })
      );
      tdAct.appendChild(btnInstall);
      tdAct.appendChild(document.createTextNode(" "));
      tdAct.appendChild(btnRun);
      tr.appendChild(tdAct);

      tbody.appendChild(tr);
    });
    return list;
  }

  // ---------------- settings ----------------
  $("btnSaveGf").addEventListener("click", () =>
    withBtn($("btnSaveGf"), async () => {
      const gf = { mode: $("gfMode").value, tcp: $("gfTcp").value.trim(), udp: $("gfUdp").value.trim() };
      log(await invoke("save_game_filter", { gf }));
      await refresh();
    })
  );

  $("btnSaveWs").addEventListener("click", () =>
    withBtn($("btnSaveWs"), async () => {
      log(await invoke("save_ws_mode", { mode: $("wsMode").value }));
      await refresh();
    })
  );

  document.querySelectorAll("[data-ipset]").forEach((btn) => {
    btn.addEventListener("click", () =>
      withBtn(btn, async () => {
        log(await invoke("ipset_switch", { target: btn.dataset.ipset }));
        await refresh();
      })
    );
  });

  $("btnIpsetUpdate").addEventListener("click", () =>
    withBtn($("btnIpsetUpdate"), async () => {
      log(await invoke("update_ipset"));
      await refresh();
    })
  );

  $("btnCuOn").addEventListener("click", () =>
    withBtn($("btnCuOn"), async () => {
      log(await invoke("set_check_updates", { enabled: true }));
      await refresh();
    })
  );

  $("btnCuOff").addEventListener("click", () =>
    withBtn($("btnCuOff"), async () => {
      log(await invoke("set_check_updates", { enabled: false }));
      await refresh();
    })
  );

  // ---------------- fakes ----------------
  async function loadFakes() {
    const list = await invoke("list_fakes");
    const tbody = document.querySelector("#fakes tbody");
    tbody.textContent = "";
    $("curDiscord").textContent = "—";
    $("curGame").textContent = "—";
    list.forEach((f, i) => {
      if (f.current_discord) $("curDiscord").textContent = f.name;
      if (f.current_game) $("curGame").textContent = f.name;

      const tr = document.createElement("tr");
      tr.appendChild(cell(String(i + 1)));
      tr.appendChild(cell(f.name));
      tr.appendChild(cell(f.hash ? f.hash.slice(0, 16) + "…" : "—", "mono"));
      const matches = [];
      if (f.current_discord) matches.push("discord");
      if (f.current_game) matches.push("game");
      tr.appendChild(cell(matches.length ? matches.join(", ") : "—"));

      const tdAct = document.createElement("td");
      const bD = button("→ Discord", "btn small");
      bD.addEventListener("click", () =>
        withBtn(bD, async () => {
          log(await invoke("replace_fake", { kind: "discord", name: f.name }));
          await loadFakes();
        })
      );
      const bG = button(t("fakes.useGame"), "btn small");
      bG.addEventListener("click", () =>
        withBtn(bG, async () => {
          log(await invoke("replace_fake", { kind: "game", name: f.name }));
          await loadFakes();
        })
      );
      tdAct.appendChild(bD);
      tdAct.appendChild(document.createTextNode(" "));
      tdAct.appendChild(bG);
      tr.appendChild(tdAct);

      tbody.appendChild(tr);
    });
    return list;
  }

  // ---------------- diagnostics ----------------
  $("btnDiag").addEventListener("click", () =>
    withBtn($("btnDiag"), async () => {
      const checks = await invoke("run_diagnostics");
      const tbody = document.querySelector("#diag tbody");
      tbody.textContent = "";
      for (const c of checks) {
        const tr = document.createElement("tr");
        tr.appendChild(cell(c.name));
        const td = document.createElement("td");
        const badge = document.createElement("span");
        badge.className = `badge ${c.status === "ok" ? "ok" : c.status === "warn" ? "warn" : "fail"}`;
        badge.textContent = String(c.status).toUpperCase();
        td.appendChild(badge);
        td.appendChild(document.createTextNode(" " + c.message));
        tr.appendChild(td);
        tbody.appendChild(tr);
      }
      log(`${t("log.diagDone")}: ${checks.length}`);
    })
  );

  // ---------------- tests & lists ----------------
  $("btnTests").addEventListener("click", () =>
    withBtn($("btnTests"), async () => {
      $("testOut").textContent = t("tests.running");
      try {
        $("testOut").textContent = await invoke("run_tests");
      } catch (e) {
        $("testOut").textContent = `${t("log.error")}: ${errText(e)}`;
      }
    })
  );

  async function loadList() {
    const name = $("listFile").value;
    try {
      $("listBody").value = await invoke("read_list", { name });
    } catch (e) {
      $("listBody").value = "";
      logError(e);
    }
  }
  $("listFile").addEventListener("change", loadList);

  $("btnSaveList").addEventListener("click", () =>
    withBtn($("btnSaveList"), async () => {
      log(await invoke("write_list", { name: $("listFile").value, content: $("listBody").value }));
    })
  );

  // ---------------- init ----------------
  (async () => {
    try {
      setMode(mode); // sync the switch with the saved/initial mode
      applyLang();
      await refresh();
      // Parity with service.bat: user lists are created on launch.
      try {
        const created = await invoke("ensure_user_lists");
        if (created.length) log(`${t("log.listsCreated")}: ${created.join(", ")}`);
      } catch { /* non-fatal */ }
      await Promise.all([loadStrategies(), loadFakes()]);
      await loadList();
      $("log").textContent = t("log.ready");
      log(t("log.statusLoaded"));
    } catch (e) {
      logError(e);
    }
    setInterval(() => {
      refresh().catch(() => {});
    }, 8000);
  })();
})();