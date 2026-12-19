'use strict';
const $ = (s) => document.querySelector(s);
const side = $('#side'),
  main = $('#main'),
  dialog = $('#dialog');
const esc = (s) =>
  String(s).replace(
    /[&<>"']/g,
    (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c],
  );
const icons = {
  extend: 'M2 5h9v12H2zM14 5h8v12h-8zM4 20h5m7 0h4',
  duplicate: 'M2 3h15v5H7v8H2zM7 8h15v13H7z',
  swap: 'M3 7h17m-4-4 4 4-4 4M21 17H4m4-4-4 4 4 4',
  power: 'M12 2v9m-5-6a9 9 0 1 0 10 0',
  screen: 'M3 4h18v13H3zM12 17v4m-5 0h10',
  laptop: 'M4 17V5h16v12M2 18h20l-1 1H3z',
  refresh: 'M20 11a8 8 0 1 0-2 6M20 4v7h-6',
  add: 'M12 5v14M5 12h14',
  close: 'M6 6l12 12M18 6 6 18',
  layout: 'M2 4h12v10H2zM8 14v4m-4 0h8M17 8h5v12h-5z',
  pip: 'M4 4h16q2 0 2 2v12q0 2-2 2H4q-2 0-2-2V6q0-2 2-2zM12 11h7v6h-7z',
  sun: 'M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0',
  dim: 'M21 12a9 9 0 1 1-9-9 9.2 9.2 0 0 0 9 9z',
  sleep: 'M21 13A9 9 0 1 1 11 3a8 8 0 0 0 10 10M17 3v6M14 6h6',
  timer: 'M20 14a8 8 0 1 1-16 0 8 8 0 1 1 16 0M10 2h4m-2 0v4m0 8 3-3m3-3 2-2',
  calendar: 'M5 5h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2M7 3v4m10-4v4M3 10h18M8 15h.2m3.8 0h.2m3.8 0h.2',
  repeat: 'M4 11V9a3 3 0 0 1 3-3h13l-3-3m3 3-3 3M20 13v2a3 3 0 0 1-3 3H4l3 3m-3-3 3-3',
  temp: 'M9 14V5a3 3 0 0 1 6 0v9a5 5 0 1 1-6 0M12 10v7m0 0v1M18 6h2m-2 4h2',
  contrast: 'M12 3a9 9 0 1 1 0 18 9 9 0 1 1 0-18M12 3v18m3-17v16m3-14v12',
  volume: 'M3 9h4l5-4v14l-5-4H3zM16 9a5 5 0 0 1 0 6M19 6a9 9 0 0 1 0 12',
  check: 'M4 12l5 5L20 6',
  info: 'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 11v5m0-9v.4',
  keyboard: 'M2 5h20v14H2zM6 9h.2m3.8 0h.2m3.8 0h.2m3.8 0h.2M6 12h.2m3.8 0h.2m3.8 0h.2m3.8 0h.2M9 15h6',
  coffee: 'M3 8h14v7a5 5 0 0 1-5 5H8a5 5 0 0 1-5-5zM17 9h1a3 3 0 0 1 0 6h-1M6 2v2m4-2v2m4-2v2',
  star: 'm12 2 3 6.5 7 1-5 5 1.2 7L12 18l-6.2 3.5 1.2-7-5-5 7-1z',
  arrow: 'M8 5l7 7-7 7',
  prefs:
    'M4 7h7m5 0h4M4 17h3m5 0h8M16 7a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0M12 17a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0',
  restore: 'M3 4v6h6M3 10a9 9 0 1 1 2 8',
  link: 'M9 15l6-6M8 10l-3 3a4.25 4.25 0 0 0 6 6l3-3m2-2 3-3a4.25 4.25 0 0 0-6-6l-3 3',
};
function icon(key, w = 18, fill = false) {
  return `<svg aria-hidden="true" width="${w}" height="${w}" viewBox="0 0 24 24" fill="${fill ? 'currentColor' : 'none'}" stroke="currentColor" stroke-linejoin="round" stroke-linecap="round" stroke-width="1.7"><path d="${icons[key]}"/></svg>`;
}
function hero(laptop) {
  return `<svg class="hero" viewBox="0 0 160 100" aria-hidden="true">
 <defs>
  <linearGradient id="sky" x2="0" y2="1"><stop stop-color="#69b9c9"/><stop offset=".62" stop-color="#ffe3b9"/><stop offset="1" stop-color="#f5b777"/></linearGradient>
  <linearGradient id="metal" x2="0" y2="1"><stop stop-color="#79898f"/><stop offset=".55" stop-color="#d4dedf"/><stop offset="1" stop-color="#a6b2b6"/></linearGradient>
  <clipPath id="bezel"><rect x="15" y="6" width="130" height="75" rx="3"/></clipPath>
 </defs>
 <g transform="${laptop ? 'translate(0 3)' : 'translate(0 -1)'}">
 ${laptop ? '' : '<path fill="url(#metal)" d="M69 80h22l2 14 8 2v2H59v-2l8-2z"/>'}
 <rect x="11" y="2" width="138" height="83" rx="6" fill="#14242c" stroke="#627379"/>
 <g clip-path="url(#bezel)"><path fill="url(#sky)" d="M15 6h130v75H15z"/>
 <circle fill="#fff3c9" cx="101" cy="32" r="11"/>
 <path d="M15 47Q34 29 57 40T103 47Q133 32 150 33V92H15" fill="#8abdb4"/>
 <path d="M15 33Q32 31 57 45T92 48Q120 35 148 54V89H15" fill="#439e99"/>
 <path d="M15 60Q43 48 68 54T116 49Q134 40 148 41V90H15" fill="#187482"/>
 <path d="M15 49Q31 47 60 65T120 60Q140 55 150 63V90H15" fill="#115563"/>
 <path d="M15 75Q26 56 63 70T118 65Q132 58 148 56V90H15" fill="#103954"/>
 </g>
 ${laptop ? '<path fill="#16252e" d="M68 5h24v3q0 2-2 2H70q-2 0-2-2z"/><path fill="url(#metal)" d="M1 85h158q0 6-10 6H11Q1 91 1 85"/><path d="M68 85h24l-3 2H71z" fill="#687579"/>' : ''}
 </g></svg>`;
}

const neutral = { dim: 100, kelvin: 6500, rgb: [100, 100, 100] };
const favorites = [
  [() => tr('原色', 'Original'), neutral, 'linear-gradient(140deg,#e8f6f9,#aabbd1)'],
  [() => tr('阅读', 'Reading'), { ...neutral, kelvin: 4900 }, 'linear-gradient(140deg,#ffebba,#edb575)'],
  [
    () => tr('夜间', 'Night'),
    { ...neutral, kelvin: 3500, dim: 68 },
    'linear-gradient(140deg,#f5b096,#955b8a)',
  ],
  [() => tr('冷白', 'Cool'), { ...neutral, kelvin: 7900 }, 'linear-gradient(140deg,#afdfed,#548bcb)'],
];
const inputs = {
  1: 'VGA',
  3: 'DVI',
  15: 'DisplayPort 1',
  16: 'DisplayPort 2',
  17: 'HDMI 1',
  18: 'HDMI 2',
  27: 'USB-C',
};
let state = { displays: [], library: { presets: {}, favorites: {} } },
  system = { locale: document.documentElement.lang === 'en' ? 'en' : 'zh-Hans' },
  d = null,
  hw = null;
let tab = 'light',
  page = ['arrange', 'settings', 'sleep'].includes(document.body.dataset.start)
    ? document.body.dataset.start
    : 'device',
  filter = 'all',
  query = '',
  scan = 0,
  ready = false,
  trialTimer = 0,
  noticeTimer = 0;
function tr(zh, en) {
  return system.locale === 'en' ? en : zh;
}
function setSystem(prefs) {
  const oldLocale = system.locale;
  // A display rescan can return settings fetched before a more recent native timer update.
  system = (prefs.sleepRevision ?? -1) < (system.sleepRevision ?? -1)
    ? { ...prefs, sleep: system.sleep, sleepRevision: system.sleepRevision }
    : prefs;
  document.documentElement.lang = tr('zh-Hans', 'en');
  if (oldLocale !== system.locale) {
    layoutError = powerError = roleError = '';
    clearTimeout(noticeTimer);
    $('#toast').classList.remove('show');
    $('#toast').textContent = '';
    if (!dialog.open) dialog.replaceChildren();
    menuKey = '';
  }
}
const name = (x) => (x.builtin ? tr('内建显示器', 'Built-in Display') : x.name);
const rate = (m) => (m.hz ? `${m.hz} Hz` : tr('自动刷新率', 'Automatic'));
const dims = (m) => `${m.w} × ${m.h}`;
const pixels = (m) => `${m.pw} × ${m.ph}`;
const ref = (x) => ({ id: x.id, uuid: x.uuid });
function toast(message) {
  const t = $('#toast');
  t.textContent = String(message);
  t.classList.add('show');
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => t.classList.remove('show'), 3900);
}
function report(e) {
  toast(e.message || e);
}
async function cmd(op, params = {}) {
  let r = await window.webkit.messageHandlers.desk.postMessage({ op, ...params });
  if (typeof r === 'string') r = JSON.parse(r);
  if (!r.ok) throw new Error(r.error || tr('操作失败', 'Operation failed.'));
  return r.data;
}
function target(op, params = {}, screen = d) {
  return cmd(op, { ...ref(screen), ...params });
}
function toggle(action, on, label) {
  return `<button class="toggle ${on ? 'on' : ''}" data-a="${action}" role="switch" aria-label="${label}" aria-checked="${!!on}"></button>`;
}
function nav(key, title, glyph) {
  return `<button data-a="${key}" class="nav ${page === key ? 'on' : ''}">${icon(glyph)}${title}</button>`;
}
let switching = false,
  secondaryUuid = '',
  powerError = '',
  roleError = '',
  menuKey = '',
  pendingRescan = false;

// Keep the same panel selected when it leaves or rejoins the desktop.
function secondaryState() {
  const screens = state.displays;
  const main = screens.find((x) => x.main && !x.virtual && !x.mirror);
  const online = screens.filter((x) => !x.main && !x.virtual);
  const saved = (state.suspended || []).filter((x) => !screens.some((s) => s.uuid === x.uuid));
  const items = [...online, ...saved];
  const pick =
    items.find((x) => x.uuid === secondaryUuid) ||
    items.find((x) => x.uuid === d?.uuid && !x.offReason) ||
    items.find((x) => !x.offReason) ||
    items[0];
  const on = online.includes(pick);
  let reason = '';
  if (!pick)
    reason = screens.some((x) => x.virtual)
      ? tr('虚拟屏请在详细信息中移除', 'Remove virtual displays in Details.')
      : tr('未检测到副屏，请检查连接', 'No secondary display. Check the connection.');
  else if (on) {
    if (pick.mirror || screens.some((x) => x.mirror === pick.id))
      reason = tr('切回扩展后可单独关闭副屏', 'Stop mirroring to turn off this display.');
    else if (!main)
      reason = tr('需要独立工作的实体主屏', 'An independent physical main display is required.');
    else reason = pick.offReason || '';
  }
  const label =
    switching === 'disconnect' || switching === 'reconnect'
      ? switching === 'disconnect'
        ? tr('关闭中…', 'Turning off…')
        : tr('打开中…', 'Turning on…')
      : !pick
        ? tr('副屏', 'Secondary')
        : on
          ? tr('副屏已开', 'Secondary on')
          : tr('副屏已关', 'Secondary off');
  return { items, pick, on, label, reason, enabled: !!pick && !reason && !switching && !trialTimer };
}
function syncSecondaryMenu() {
  const { pick, on, label, enabled } = secondaryState();
  const title = pick
    ? `${tr('副屏', 'Secondary')} · ${name(pick)}${switching ? ' · ' + label : ''}`
    : tr('副屏 · 未检测到', 'Secondary · None detected');
  const target = pick ? ref(pick) : {};
  const key = JSON.stringify([title, on, enabled, target]);
  if (key === menuKey) return;
  menuKey = key;
  cmd('secondaryMenu', { title, on, enabled, ...target }).catch((err) => {
    menuKey = '';
    report(err);
  });
}
// The main display is a macOS setting. With more than two panels the
// secondary picker chooses which of the other displays the switch controls.
function roleChoices() {
  const screens = state.displays;
  const primary = screens.find((x) => x.main);
  const { items, pick } = secondaryState();
  const independent = (x) => !x.virtual && !x.mirror && !screens.some((s) => s.mirror === x.id);
  const options = screens.filter((x) => x === primary || independent(x));
  const locked =
    !!switching ||
    !!trialTimer ||
    !primary ||
    primary.mirror ||
    screens.some((x) => x.mirror === primary.id);
  const swap = !locked && !primary.virtual && options.includes(pick);
  const pair = swap && items.length === 1;
  return { primary, pick, options, secondary: pair ? [...items, primary] : items, locked, swap, pair };
}
function roleBar() {
  const { primary, pick, options, secondary, locked, swap } = roleChoices();
  const field = (id, label, items, selected, title) => {
    const disabled = items.length < 2 || (id === 'primary' ? locked : switching || trialTimer);
    const rows = items
      .map((x) => {
        const duplicate = items.some((s) => s !== x && name(s) === name(x));
        const suffix = !state.displays.includes(x)
          ? tr('已关', 'Off')
          : x.mirror
            ? tr('镜像', 'Mirrored')
            : '';
        const text = name(x) + (duplicate ? ' · ' + x.id : '') + (suffix ? ' · ' + suffix : '');
        return `<option value="${esc(x.uuid)}" ${x === selected ? 'selected' : ''}>${esc(text)}</option>`;
      })
      .join('');
    return `<label class="role-field" for="${id}"><span>${label}</span>
    <select id="${id}" aria-label="${tr(`选择${label}`, `Choose ${label.toLowerCase()} display`)}" title="${esc(title)}" ${disabled ? 'disabled' : ''}>
    ${selected ? '' : `<option value="" selected>${tr('未连接', 'Not connected')}</option>`}${rows}</select></label>`;
  };
  const action = swap
    ? tr('互换主屏和副屏，保留屏幕相对位置', 'Swap the main and secondary displays without moving them')
    : !pick
      ? tr('请连接另一台显示器', 'Connect another display')
      : !state.displays.includes(pick)
        ? tr('先打开副屏再互换', 'Turn on the secondary display before swapping')
        : tr('需要两台独立的实体显示器', 'Two independent physical displays are required');
  return `<section class="roles" aria-label="${tr('主副屏设置', 'Main and secondary displays')}" aria-busy="${switching === 'main'}">
    ${field('primary', tr('主屏', 'Main'), options, primary, tr('选择 macOS 主显示器', 'Choose the main display for macOS'))}
    <button data-a="swap-roles" class="swap" aria-label="${tr('互换主副屏', 'Swap main and secondary displays')}" title="${esc(action)}" ${swap ? '' : 'disabled'}>${icon('swap', 17)}${switching === 'main' ? tr('切换中…', 'Swapping…') : tr('互换', 'Swap')}</button>
    ${field('secondary', tr('副屏', 'Secondary'), secondary, pick, secondary.includes(primary) ? tr('选择副屏，另一台会成为主屏', 'Choose the secondary display. The other display becomes the main display.') : tr('选择副屏开关控制的屏幕', 'Choose which display the secondary switch controls'))}
    ${roleError ? `<div class="role-error" role="alert">${esc(roleError)} <button data-a="refresh-roles" class="flat">${tr('重新检测', 'Rescan')}</button></div>` : ''}
  </section>`;
}
function chooseRole(id, uuid) {
  const { primary, pick, options, secondary, locked, pair } = roleChoices();
  if (switching || trialTimer || dialog.open || (locked && id === 'primary')) return;
  if (id === 'primary') {
    const next = options.find((x) => x.uuid === uuid);
    if (next && next !== primary) return changeScreens('main', next);
  } else if (pair && uuid === primary.uuid) {
    return changeScreens('main', pick);
  } else if (secondary.some((x) => x.uuid === uuid)) {
    secondaryUuid = uuid;
    powerError = roleError = '';
    render();
  }
}
// "复制" and "镜像" are two names for the same Quartz arrangement. The
// display selected for brightness is not necessarily the mirror follower.
let layoutError = '',
  layoutUndo = null,
  layoutDrag = null;
function modePair() {
  const screens = state.displays;
  const { pick, on } = secondaryState();
  const target = on ? pick : null;
  const primary = screens.find((s) => s.main && !s.mirror);
  const sources = screens.filter((s) => !s.mirror && s !== target);
  const copy = !!target?.mirror;
  const source = copy ? sources.find((s) => s.id === target.mirror) : primary;
  const blocked =
    !target ||
    !primary ||
    !!switching ||
    !!trialTimer ||
    (!copy && screens.some((s) => s.mirror === target.id));
  return { target, source, sources, copy, blocked };
}
function modePicker() {
  const { target, source, copy, blocked } = modePair();
  if (!target) return '';
  return `<select id="desktopMode" title="${esc(name(target))} · ${copy ? tr('正在复制', 'Mirroring ') : tr('可复制', 'Can mirror ')}${esc(source ? name(source) : tr('主屏', 'Main'))}" aria-label="${tr('副屏显示模式', 'Secondary display mode')}" ${blocked ? 'disabled' : ''}>
  <option value="extend" ${copy ? '' : 'selected'}>${tr('扩展屏幕', 'Extend')}</option>
  <option value="duplicate" ${copy ? 'selected' : ''}>${tr('复制（镜像）', 'Mirror')}</option></select>`;
}
function modeButtons() {
  const { target, source, sources, copy, blocked } = modePair();
  const chooser =
    !copy && target && sources.length > 1
      ? `<label>${tr('镜像源', 'Mirror source')} <select id="source" aria-label="${tr('镜像源', 'Mirror source')}" ${blocked ? 'disabled' : ''}>${sources.map((s) => `<option value="${s.uuid ? esc(s.uuid) : ''}" ${source === s ? 'selected' : ''}>${esc(name(s))}</option>`).join('')}</select></label>`
      : '';
  const hint =
    switching === 'mirror'
      ? tr('正在切换显示模式…', 'Switching display mode…')
      : !target
        ? tr('连接或打开副屏后可切换', 'Connect or turn on a secondary display.')
        : copy
          ? tr(
              `${name(target)} 正在复制 ${source ? name(source) : '主屏'}`,
              `${name(target)} mirrors ${source ? name(source) : 'the main display'}`,
            )
          : blocked && !switching
            ? tr('请先解除该屏幕上的其他镜像', 'Stop other displays from mirroring this one first.')
            : tr(`${name(target)} 独立显示桌面`, `${name(target)} extends the desktop`);
  return `<div class="desktop-options">
  <div class="desktop-status"><strong>${tr('显示模式', 'Display mode')}</strong><span title="${esc(hint)}">${esc(hint)}</span></div>
  <div class="segment" role="group" aria-label="${tr('副屏显示模式', 'Secondary display mode')}">
  <button data-a="extend" aria-pressed="${!!target && !copy}" ${blocked || !copy ? 'disabled' : ''} class="${target && !copy ? 'on' : ''}">${icon('extend', 17)}${tr('扩展屏幕', 'Extend')}</button>
  <button data-a="duplicate" aria-pressed="${copy}" ${blocked || copy ? 'disabled' : ''} class="${copy ? 'on' : ''}">${icon('duplicate', 17)}${tr('复制（镜像）', 'Mirror')}</button>
  </div>${chooser}</div>`;
}
function setDesktopMode(action) {
  const { target, source, sources, copy, blocked } = modePair();
  const duplicate = action === 'duplicate';
  if (blocked || dialog.open || copy === duplicate) return;
  const selected = $('#source');
  const src = duplicate ? (selected ? sources.find((s) => s.uuid === selected.value) : source) : null;
  if (duplicate && !src)
    return toast(tr('镜像源已变化，请重新检测', 'The mirror source changed. Scan again.'));
  return changeScreens('mirror', target, { source: src?.id ?? null, sourceUuid: src?.uuid ?? null });
}
function layoutSnapshot() {
  return desktopSnapshot(state.displays);
}
function applyDrop(screen, position) {
  if (
    switching ||
    layoutDrag ||
    trialTimer ||
    dialog.open ||
    screen.mirror ||
    !position ||
    (position.x === screen.x && position.y === screen.y)
  )
    return;
  return changeScreens('arrange', screen, { x: position.x, y: position.y, screens: layoutSnapshot() });
}
function checkDrop(screen, params) {
  const after = layoutSnapshot();
  const landed = matchesDrop(after, screen, params);
  if (landed) {
    layoutUndo = {
      after: JSON.stringify(after),
      uuid: screen.uuid,
      position: screen.main ? { x: -params.x, y: -params.y } : { x: screen.x, y: screen.y },
    };
  }
  return landed;
}
function screenActions() {
  const { pick, on, label, reason, enabled } = secondaryState();
  const title =
    reason ||
    tr(
      `${on ? '关闭' : '打开'}「${name(pick)}」${on ? '，保留主屏，窗口可能移动' : ''}`,
      on ? `Turn off ${name(pick)}. Windows may move to the main display.` : `Turn on ${name(pick)}`,
    );
  const note = powerError || reason;
  return `<div class="powerbar">
    <div class="power-controls">
    <button data-a="awake" class="btn" title="${tr('防止所有显示器因空闲而休眠', 'Keep all displays awake while idle')}" aria-label="${tr('保持常亮', 'Keep Awake')}" aria-pressed="${!!system.awake}">${icon('coffee', 16)}${system.awake ? tr('常亮已开', 'Awake') : tr('保持常亮', 'Keep Awake')}</button>
    <button class="btn" data-a="secondary-toggle" role="switch" aria-label="${tr('副屏', 'Secondary display')}${pick ? ' · ' + esc(name(pick)) : ''}" aria-checked="${on}" aria-busy="${!!switching}" title="${esc(title)}" ${enabled ? '' : 'disabled'}>${label}<span aria-hidden="true" class="toggle ${on ? 'on' : ''}"></span></button>
    </div>
    ${page === 'device' ? modePicker() : ''}
    ${note ? `<div class="power-note ${powerError ? 'danger' : ''}" role="status"><span>${esc(note)}</span><button data-a="power-refresh" class="flat" ${switching ? 'disabled' : ''}>${tr('重新检测', 'Rescan')}</button></div>` : ''}
  </div>`;
}
function switchScreen(savedUuid) {
  if (switching || dialog.open || trialTimer) return;
  const { pick, on, enabled } = secondaryState();
  const screen = savedUuid ? state.suspended?.find((s) => s.uuid === savedUuid) : pick;
  if (!screen || (!savedUuid && !enabled)) return;
  return changeScreens(!savedUuid && on ? 'disconnect' : 'reconnect', screen);
}

async function changeScreens(op, screen, params = {}) {
  if (switching || trialTimer || !screen || layoutDrag) return;
  const { primary, pick } = roleChoices();
  const power = op === 'disconnect' || op === 'reconnect';
  if (op !== 'main' && !screen.main && !screen.virtual) secondaryUuid = screen.uuid;
  switching = op;
  ++scan;
  layoutError = powerError = roleError = '';
  render();
  let failure = '',
    message = '';
  try {
    // Bind each command to the original ID and UUID, including when the
    // list changes between a click and the next native queue turn.
    await target(op, params, screen);
  } catch (e) {
    failure = e.message || String(e);
  }
  try {
    await refresh(op === 'arrange' ? screen.id : undefined, true);
    const found = state.displays.find((s) => s.uuid === screen.uuid);
    const label = name(screen);
    if (op === 'main') {
      if (!found?.main)
        failure ||= tr(
          `系统未确认「${label}」已设为主屏`,
          `macOS did not confirm ${label} as the main display.`,
        );
      else if (!pick || pick.uuid === screen.uuid) secondaryUuid = primary?.uuid || '';
      message = tr(`已将「${label}」设为主屏`, `${label} is now the main display.`);
    } else if (op === 'arrange') {
      if (!checkDrop(screen, params))
        failure ||= tr(
          '系统未按预览调整位置，已重新读取实际排列',
          'macOS adjusted the display positions. The map shows the current layout.',
        );
      message = tr('已更新屏幕排列', 'Display arrangement updated.');
    } else if (op === 'mirror') {
      const source =
        params.source != null ? state.displays.find((s) => s.uuid === params.sourceUuid) : null;
      if (!found || (params.source == null ? !!found.mirror : !source || found.mirror !== source.id)) {
        failure ||= tr(
          '系统未确认显示模式切换，请重新检测',
          'macOS did not confirm the new display mode. Scan again.',
        );
      }
      message = source
        ? tr(`「${label}」正在复制「${name(source)}」`, `${label} now mirrors ${name(source)}.`)
        : tr(`「${label}」已恢复扩展显示`, `${label} now extends the desktop.`);
    } else if (power) {
      const saved = state.suspended?.some((s) => s.uuid === screen.uuid);
      const close = op === 'disconnect';
      if (!(close ? !found && saved : found && !saved))
        failure ||= tr(
          `系统未确认「${label}」已${close ? '关闭' : '打开'}，请重新检测`,
          `macOS did not confirm that ${label} is ${close ? 'off' : 'on'}. Scan again.`,
        );
      message = tr(`已${close ? '关闭' : '打开'}「${label}」`, `${label} is ${close ? 'off' : 'on'}.`);
    }
  } catch (e) {
    failure ||=
      tr('无法确认显示器状态，', 'Unable to verify display status. ') + (e.message || String(e));
  } finally {
    switching = false;
    if (op === 'main') roleError = failure;
    else if (power) powerError = failure;
    else layoutError = failure;
    render();
    toast(failure || message);
    if (pendingRescan) {
      pendingRescan = false;
      window.rescan();
    }
  }
}
window.manageSecondary = (expected) => {
  const { pick, on } = secondaryState();
  if (expected && (pick?.id !== expected.id || pick?.uuid !== expected.uuid || on !== expected.on)) {
    toast(tr('显示器状态已更新，请重新选择。', 'The displays changed. Select the display again.'));
    return window.rescan();
  }
  if (dialog.open || layoutDrag) {
    toast(tr('请先完成当前操作。', 'Finish the current action first.'));
    return;
  }
  return switchScreen();
};
function renderSide() {
  side.innerHTML = `<div class="brand"><span class="mark">${icon('screen', 21)}</span>LumaDesk</div>
 <div class="side-title">${tr('显示器', 'Displays')} · ${state.displays.length}<button data-a="refresh" title="${tr('重新检测', 'Rescan')} ⌘R" aria-label="${tr('重新检测', 'Rescan')}" class="square">${icon('refresh', 15)}</button></div>
 ${state.displays
   .map(
     (
       x,
     ) => `<button data-a="device" data-v="${x.id}" class="nav device ${page === 'device' && x.id === d?.id ? 'on' : ''}">
 ${icon(x.builtin ? 'laptop' : 'screen', 21)}<span>${esc(name(x))}<small>${dims(x.current)}</small></span>${x.main ? `<i class="live" title="${tr('主显示器', 'Main display')}"></i>` : ''}</button>`,
   )
   .join('')}
 ${(state.suspended || []).map((x) => `<button data-a="reconnect" data-v="${x.id}" data-uuid="${esc(x.uuid)}" ${switching ? 'disabled' : ''} class="nav device reconnect" title="${esc(tr(`恢复「${name(x)}」`, `Reconnect ${name(x)}`))}">${icon('power', 20)}<span>${esc(name(x))}<small>${tr('恢复副屏', 'Reconnect')}</small></span></button>`).join('')}
 ${nav('virtual', tr('新建虚拟屏', 'New Virtual Display'), 'add')}
 <hr><div class="side-title">${tr('多屏工具', 'Display Tools')}</div>
 ${nav('arrange', tr('屏幕排列', 'Arrangement'), 'layout')}
 ${nav('pip', tr('画中画', 'Picture in Picture'), 'pip')}
 <button data-a="sleep" class="nav ${page === 'sleep' ? 'on' : ''}">${icon('sleep')}${tr('睡眠定时', 'Sleep timer')}<i class="live" id="sleepIndicator" ${system.sleep ? '' : 'hidden'} title="${tr('已定时', 'Sleep scheduled')}"></i></button>
 <div class="grow"></div>
 <div class="nav quick">${icon('coffee', 16)}<span class="grow">${tr('保持常亮', 'Keep Awake')}</span>${toggle('awake', system.awake, tr('保持常亮', 'Keep Awake'))}</div>
 ${nav('settings', tr('设置与快捷键', 'Settings'), 'prefs')}`;
}
function header() {
  const m = d.current;
  return `<div class="head">${hero(d.builtin)}<div class="grow">
 <div class="screen-title"><h1 title="${esc(d.name)}">${esc(name(d))}</h1><span class="sub">${d.mirror ? tr('镜像屏', 'Mirrored') : d.main ? tr('主显示器', 'Main display') : d.virtual ? tr('虚拟屏', 'Virtual display') : tr('副屏', 'Secondary')}</span></div>
 <div class="flex"><span class="sub">${dims(m)} &nbsp;·&nbsp; ${rate(m)}</span>${m.hidpi ? '<span class="badge">HiDPI</span>' : ''}</div>
 </div>${screenActions()}</div>
 <nav class="tabs">${[['light', tr('亮度与色彩', 'Brightness & Color')], ['modes', tr('分辨率与刷新率', 'Resolution & Refresh')], ...(!d.builtin && !d.virtual ? [['sound', tr('音量与输入源', 'Audio & Input')]] : []), ['info', tr('详细信息', 'Details')]].map(([k, t]) => `<button class="${k === tab ? 'on' : ''}" data-a="tab" data-v="${k}">${t}</button>`).join('')}</nav>`;
}
function slider(key, title, glyph, value, min = 0, max = 100, step = 1, bar = null) {
  const p = (100 * (value - min)) / (max - min);
  const sig = bar ? `<i class="swatch" style="--swatch:${bar}"></i>` : icon(glyph, 19);
  return `<div class="adjust"><label class="flex" for="adj-${key}">${sig}${title}</label>
 <input id="adj-${key}" type="range" data-control="${key}" class="${key}" min="${min}" max="${max}" value="${value}" step="${step}" style="--p:${p}%;${bar ? '--bar:' + bar : ''}">
 <output for="adj-${key}">${value}${key === 'kelvin' ? ' K' : '%'}</output></div>`;
}
function setting(title, description, control) {
  return `<div class="setting"><div><h3>${title}</h3>${description ? `<p>${description}</p>` : ''}</div>${control}</div>`;
}
function hwSlider(k, label, glyph) {
  if (!hw)
    return `<div class="setting">${label}<span class="sub">${tr('读取中…', 'Reading…')}</span></div>`;
  if (hw[k] == null)
    return setting(
      label,
      esc(hw.errors[k] || tr('未检测到此控制项', 'This control was not detected.')),
      `<span class="sub">${tr('不可用', 'Unavailable')}</span>`,
    );
  return slider(k, label, glyph, hw[k]);
}
function same(a, b) {
  return a.dim === b.dim && a.kelvin === b.kelvin && a.rgb.every((v, i) => v === b.rgb[i]);
}
function light() {
  const t = d.tone;
  const profiles = Object.keys(state.library.presets);
  return `<div class="section"><h2>${tr('亮度', 'Brightness')}</h2>${d.virtual ? '' : `<span class="sub">${d.builtin ? tr('系统背光', 'System backlight') : tr('DDC/CI 硬件控制', 'DDC/CI hardware controls')}</span>`}</div>
 <div class="card">${d.virtual ? '' : hwSlider('brightness', tr('硬件亮度', 'Hardware brightness'), 'sun')}
 ${slider('dim', tr('软件亮度', 'Software brightness'), 'dim', t.dim, 10)}
 ${!d.builtin && !d.virtual ? hwSlider('contrast', tr('对比度', 'Contrast'), 'contrast') : ''}
 ${!d.virtual && state.displays.filter((x) => !x.virtual).length > 1 ? setting(tr('同步硬件亮度', 'Sync brightness'), tr('按相同百分比调整其他实体屏幕', 'Set other physical displays to the same percentage.'), toggle('sync', state.sync, tr('同步硬件亮度', 'Sync brightness'))) : ''}</div>
 <div class="section"><h2>${tr('色彩预设', 'Color Presets')}</h2><button class="flat" data-a="save">${icon('add', 15)}${tr('保存当前预设', 'Save Preset')}</button></div>
 <div class="presets">${favorites.map(([title, tone, color], i) => `<button data-a="apply" data-v="${i}" class="preset ${same(t, tone) ? 'on' : ''}"><span class="swatch" style="--swatch:${color}"></span>${title()}</button>`).join('')}</div>
 ${profiles.length ? `<div class="flex wrap" style="margin-top:10px">${profiles.map((p, i) => `<div class="userpreset"><button data-a="custom" data-v="${i}">${esc(p)}</button><button title="${tr('删除预设', 'Delete preset')}" data-a="delete" data-v="${i}">${icon('close', 14)}</button></div>`).join('')}</div>` : ''}
 <div class="section"><h2>${tr('色彩微调', 'Color Adjustments')}</h2><div class="flex"><button class="flat" data-a="icc">${tr('ICC 描述文件…', 'ICC Profile…')}</button><button class="flat" data-a="reset">${icon('restore', 14)}${tr('恢复原色', 'Reset Colors')}</button></div></div>
 <div class="card">${slider('kelvin', tr('色温', 'Color temperature'), 'temp', t.kelvin, 2000, 10000, 50)}
 <details id="rgb"><summary>${tr('RGB 通道增益', 'RGB channel gain')}</summary>${[tr('红色', 'Red'), tr('绿色', 'Green'), tr('蓝色', 'Blue')].map((s, i) => slider('rgb' + i, s, '', t.rgb[i], 20, 100, 1, ['#e86e66', '#46ac83', '#5391e8'][i])).join('')}</details></div>
 <p class="note">${tr('软件亮度和色彩仅在 LumaDesk 运行期间生效。恢复原色不会改变硬件亮度。', 'Software brightness and color adjustments last while LumaDesk is running. Reset Colors leaves hardware brightness unchanged.')}</p>`;
}
function sound() {
  const input = hw?.input;
  return `<div class="section"><h2>${tr('外屏音频', 'Monitor Audio')}</h2><span class="sub">DDC/CI</span></div><div class="card">
 ${hwSlider('volume', tr('硬件音量', 'Hardware volume'), 'volume')}
 ${setting(tr('静音', 'Mute'), esc(hw?.errors?.mute || ''), hw?.mute != null ? toggle('mute', hw.mute === 1, tr('静音', 'Mute')) : `<span class="sub">${tr('不可用', 'Unavailable')}</span>`)}</div>
 <div class="section"><h2>${tr('视频输入源', 'Video Input')}</h2></div><div class="card">
 ${setting(
   tr('当前接口', 'Current input'),
   esc(hw?.errors?.input || ''),
   input != null
     ? `<select aria-label="${tr('切换输入源', 'Switch input')}" id="inputSource">${!inputs[input] ? `<option value="${input}">${tr(`接口 ${input}`, `Input ${input}`)}</option>` : ''}${Object.entries(
         inputs,
       )
         .map(([k, n]) => `<option value="${k}" ${+k === input ? 'selected' : ''}>${n}</option>`)
         .join('')}</select>`
     : `<span class="sub">${tr('不可用', 'Unavailable')}</span>`,
 )}</div>
 <p class="note">${tr('列表使用通用接口编号，实际支持情况取决于显示器。切换输入源可能导致画面中断，需要在显示器上手动切回。', 'Input numbers may vary by monitor. Switching inputs can interrupt video. You may need the monitor’s buttons to switch back.')}</p>`;
}

function modeRows() {
  const stars = state.library.favorites[d.uuid] || [];
  const groups = new Map();
  for (const m of d.modes) {
    if ((filter === 'hi' && !m.hidpi) || (filter === 'fav' && !stars.includes(m.key))) continue;
    const sig = `${m.w}x${m.h}:${m.pw}x${m.ph}`;
    if (!sig.includes(query.toLowerCase().replaceAll('×', 'x').replace(/\s/g, ''))) continue;
    if (!groups.has(sig)) groups.set(sig, []);
    groups.get(sig).push(m);
  }
  const rows = [...groups.values()].sort(
    (a, b) => b[0].w - a[0].w || b[0].h - a[0].h || b[0].pw - a[0].pw,
  );
  return (
    rows
      .map((g) => {
        g.sort((a, b) => b.hz - a.hz);
        const m = g.find((x) => x.id === d.current.id) || g.find((x) => x.hz === d.current.hz) || g[0];
        const on = m.id === d.current.id,
          fav = stars.includes(m.key);
        return `<div class="setting mode-row">
    <button class="square ${fav ? 'on' : ''}" data-a="favorite" title="${tr('收藏所选分辨率与刷新率', 'Add this resolution and refresh rate to favorites')}" aria-label="${tr('收藏此模式', 'Favorite this mode')}">${icon('star', 17, fav)}</button>
    <div class="grow"><div class="mode-title">${dims(m)} ${m.hidpi ? '<span class="badge">HiDPI</span>' : ''}</div><div class="sub">${tr(`渲染 ${pixels(m)}`, `Rendered at ${pixels(m)}`)}</div></div>
    <select aria-label="${tr(`${dims(m)} 刷新率`, `Refresh rate for ${dims(m)}`)}" class="rate">${g.map((r) => `<option value="${r.id}" ${r.id === m.id ? 'selected' : ''}>${rate(r)}</option>`).join('')}</select>
    <button data-a="try" class="btn compact" ${on || d.mirror ? 'disabled' : ''}>${on ? tr('当前', 'Current') : tr('试用', 'Try')}</button></div>`;
      })
      .join('') ||
    `<div class="empty">${filter === 'fav' ? tr('还没有收藏。点击模式左侧的星标即可添加。', 'No favorites yet. Click the star beside a mode to add it.') : tr('没有匹配的显示模式', 'No matching display modes.')}</div>`
  );
}
function modes() {
  return `<div class="between"><div class="segment">${[
    ['all', tr('全部', 'All')],
    ['hi', 'HiDPI'],
    ['fav', tr('收藏', 'Favorites')],
  ]
    .map(
      ([k, t]) =>
        `<button data-a="filter" data-v="${k}" class="${filter === k ? 'on' : ''}">${t}</button>`,
    )
    .join('')}</div>
 <input id="query" type="search" aria-label="${tr('搜索分辨率', 'Search resolutions')}" placeholder="${tr('搜索分辨率', 'Search resolutions')}" value="${esc(query)}"></div>
 <div class="section"><h2>${tr('桌面尺寸', 'Desktop Size')}</h2><span class="sub">${d.mirror ? tr('请先解除镜像再切换模式', 'Stop mirroring before changing modes.') : tr('试用后 15 秒内未确认将自动还原', 'Confirm within 15 seconds to keep the mode.')}</span></div>
 <div class="card modebox">${modeRows()}</div><p class="note">${tr('渲染尺寸是系统绘制画面使用的像素数，可能与面板的物理分辨率不同。', 'The render size is the number of pixels macOS draws. It may differ from the panel’s physical resolution.')}</p>`;
}
function info() {
  const m = d.current;
  const hidpi = d.modes.filter((x) => x.hidpi).length;
  const fields = [
    [tr('设备名称', 'Device name'), d.name],
    [tr('显示器 ID', 'Display ID'), d.id],
    ['UUID', d.uuid],
    [
      tr('连接类型', 'Connection'),
      d.builtin
        ? tr('内建', 'Built-in')
        : d.virtual
          ? tr('虚拟', 'Virtual')
          : tr('外接或系统扩展', 'External or system extension'),
    ],
    [tr('桌面尺寸', 'Desktop size'), dims(m)],
    [tr('渲染尺寸', 'Render size'), pixels(m)],
    [tr('刷新率', 'Refresh rate'), rate(m)],
    [tr('位置', 'Position'), `${d.x}, ${d.y}`],
    [
      tr('可用模式', 'Available modes'),
      tr(`${d.modes.length} 个，其中 ${hidpi} 个 HiDPI`, `${d.modes.length} total, ${hidpi} HiDPI`),
    ],
  ];
  return `<div class="card">${fields.map(([k, v]) => `<div class="info"><span>${k}</span><span>${esc(v)}</span></div>`).join('')}</div>
 ${d.virtual ? `<div class="section"><button class="btn danger" data-a="remove">${tr('移除虚拟屏', 'Remove Virtual Display')}</button></div>` : ''}
 ${!d.builtin && !d.virtual ? `<div class="section"><p>${tr('EDID 包含显示器型号和序列号。分享前请检查内容。', 'EDID includes the monitor model and may include a serial number. Check it before sharing.')}</p><button data-a="edid" class="btn">${tr('导出 EDID…', 'Export EDID…')}</button></div>` : ''}`;
}
function mapGeometry(screens) {
  const x = Math.min(...screens.map((m) => m.x)),
    y = Math.min(...screens.map((m) => m.y));
  const w = Math.max(...screens.map((m) => m.x + m.w)) - x;
  const h = Math.max(...screens.map((m) => m.y + m.h)) - y;
  const scale = Math.min(528 / w, 164 / h);
  return { scale, left: (600 - w * scale) / 2 - x * scale, top: (210 - h * scale) / 2 - y * scale };
}
function mapTiles(screens, selected) {
  const { scale, left, top } = mapGeometry(screens);
  return screens
    .map((m) => {
      const a = m.w * scale,
        b = m.h * scale,
        chosen = m.id === selected;
      const copies = state.displays.filter((s) => s.mirror === m.id);
      const font = Math.min(15, b * 0.21, a / Math.max(6, [...name(m)].length + 1));
      const badge = copies.length
        ? tr(`${copies.length + 1} 块屏幕 · 镜像`, `${copies.length + 1} mirrored displays`)
        : m.main
          ? tr('主屏', 'Main')
          : m.virtual
            ? tr('虚拟屏', 'Virtual display')
            : tr('副屏', 'Secondary');
      const text = badge + (a > 133 && b > 68 && !copies.length ? ' · ' + dims(m.current) : '');
      return `<g data-a="focus" data-v="${m.id}" role="button" tabindex="0" aria-label="${esc(name(m))}${tr('，', ', ')}${badge}" aria-pressed="${chosen}" transform="translate(${left + m.x * scale} ${top + m.y * scale})">
      <title>${esc([m, ...copies].map(name).join(' · '))}</title>
      ${copies.length ? `<rect x="9" y="9" width="${Math.max(1, a - 4)}" height="${Math.max(1, b - 4)}" rx="9" fill="var(--sub)" opacity=".4"/>` : ''}
      <rect class="panel" x="2" y="2" width="${Math.max(1, a - 4)}" height="${Math.max(1, b - 4)}" rx="9" fill="${chosen ? 'url(#aqua)' : 'url(#slate)'}" stroke="${chosen ? '#49b9ae' : '#8198a4'}" stroke-width="1.5"/>
      ${m.main ? `<rect x="9" y="8" width="${Math.max(1, a - 18)}" height="4" rx="2" fill="#ffffffe0"/>` : ''}
      <text x="${a / 2}" y="${b / 2 - (b > 45 ? 6 : 0)}" dominant-baseline="central" text-anchor="middle" fill="white" font-size="${font}" font-weight="600">${esc(name(m))}</text>
      ${b > 45 ? `<text x="${a / 2}" y="${b / 2 + 14}" text-anchor="middle" dominant-baseline="central" fill="#ffffffcf" font-size="${Math.min(11, a / 9)}">${text}</text>` : ''}
    </g>`;
    })
    .join('');
}
function map() {
  const screens = state.displays.filter((s) => !s.mirror);
  if (!screens.length) return '';
  const active = d?.mirror || d?.id;
  const canDrag = screens.length > 1 && !switching;
  const hint =
    switching === 'arrange'
      ? tr('正在应用屏幕排列…', 'Applying arrangement…')
      : screens.length > 1
        ? tr('拖动屏幕调整位置，松开后自动贴边。', 'Drag a display. Release to snap it into place.')
        : state.displays.length > 1
          ? tr(
              '复制模式下位置相同。切换到扩展屏幕后可拖动。',
              'Mirrored displays share a position. Choose Extend to move them.',
            )
          : tr('接入另一台屏幕后可调整位置。', 'Connect another display to adjust the layout.');
  return `<div class="map ${canDrag ? 'movable' : ''}" aria-label="${tr('屏幕位置', 'Display positions')}">
    <svg viewBox="0 0 600 210">
    <defs>
      <linearGradient id="aqua" x2=".6" y2="1"><stop stop-color="#218d8d"/><stop offset="1" stop-color="#09575e"/></linearGradient>
      <linearGradient id="slate" x2=".6" y2="1"><stop stop-color="#607b8b"/><stop offset="1" stop-color="#364e63"/></linearGradient>
    </defs><g class="tiles">${mapTiles(screens, active)}</g></svg>
    <span class="drag-tag" hidden></span>
  </div>
  <div class="map-caption"><span id="layoutHint" role="status">${hint}</span>
    ${layoutUndo ? `<button class="flat" data-a="undo-drop" ${switching ? 'disabled' : ''}>${icon('restore', 14)}${tr('撤销移动', 'Undo Move')}</button>` : ''}
  </div>`;
}

function arrange() {
  const pick = `<select id="layoutTarget" aria-label="${tr('选择显示器', 'Select display')}">${state.displays.map((x) => `<option value="${x.id}" ${x === d ? 'selected' : ''}>${esc(name(x))}</option>`).join('')}</select>`;
  return `<div class="tools layout-tools"><div class="between"><h1>${tr('屏幕排列', 'Arrangement')}</h1>${screenActions()}</div>
  ${modeButtons()}
  ${map()}
  ${d ? `<div class="section">${pick}<span class="sub">${d.main ? tr('主显示器', 'Main display') : d.mirror ? tr('正在镜像', 'Mirroring') : tr('扩展屏', 'Extended')} &nbsp; (${d.x}, ${d.y})</span></div>` : ''}
  ${
    state.displays.length < 2
      ? `<div class="card">${setting(tr('当前只有一台显示器', 'One display connected'), tr('连接外屏或创建虚拟屏后可以使用扩展桌面。', 'Connect a monitor or create a virtual display to extend the desktop.'), `<button class="btn" data-a="virtual">${tr('新建虚拟屏', 'New Virtual Display')}</button>`)}</div>`
      : !d.main && !d.mirror
        ? `
 <div class="card">
 ${setting(tr('主显示器', 'Main display'), tr('保留现有屏幕的相对位置', 'Keep the current layout.'), `<button class="btn" data-a="main">${tr('设为主屏', 'Make Main')}</button>`)}
 ${setting(tr('相对主屏的位置', 'Position relative to main'), tr('沿对应边缘居中对齐', 'Center along an edge.'), `<div class="segment">${[tr('左侧', 'Left'), tr('右侧', 'Right'), tr('上方', 'Above'), tr('下方', 'Below')].map((v, i) => `<button data-a="move" data-v="${i}">${v}</button>`).join('')}</div>`)}
 ${setting(tr('自定义坐标', 'Coordinates'), tr('以桌面点数为单位', 'In desktop points.'), `<div class="flex"><input aria-label="${tr('X 坐标', 'X coordinate')}" id="posX" type="number" style="width:85px" value="${d.x}"><input aria-label="${tr('Y 坐标', 'Y coordinate')}" id="posY" type="number" style="width:85px" value="${d.y}"><button class="btn" data-a="position">${tr('移动', 'Move')}</button></div>`)}
 </div>`
        : ''
  }
 ${d?.virtual ? `<div class="section"><button data-a="remove" class="btn danger">${tr('移除虚拟屏', 'Remove Virtual Display')}</button></div>` : ''}</div>`;
}
let changingLanguage = false;
async function changeLanguage(value) {
  if (changingLanguage) return;
  changingLanguage = true;
  $('#language').disabled = true;
  try {
    const prefs = await cmd('language', { value });
    setSystem(prefs);
    // Rebuild the main panel and the native secondary menu immediately.
    render();
    // Refresh localized device warnings, hardware errors and the shortcut target.
    await refresh();
  } finally {
    changingLanguage = false;
    const picker = $('#language');
    if (picker) picker.disabled = false;
  }
}
// The native scheduler owns the task. The web view keeps only an editable draft
// and paints the remaining time from the absolute deadline.
let sleepDraft, sleepClockInterval, sleepPending = false;
const twoDigits = (v) => String(v).padStart(2, '0');
const localDate = (date) =>
  `${date.getFullYear()}-${twoDigits(date.getMonth() + 1)}-${twoDigits(date.getDate())}`;
const localTime = (date) => `${twoDigits(date.getHours())}:${twoDigits(date.getMinutes())}`;
function sleepDay(date) {
  const day = localDate(date);
  const now = new Date();
  if (day === localDate(now)) return tr('今天', 'Today');
  now.setDate(now.getDate() + 1);
  return day === localDate(now) ? tr('明天', 'Tomorrow') : day;
}
function sleepLabel(mode) {
  if (mode === 'countdown') return tr('倒计时', 'Countdown');
  if (mode === 'daily') return tr('每天', 'Daily');
  return tr('指定时间', 'One time');
}
function newSleepDraft() {
  const active = system.sleep;
  const next = new Date(Date.now() + 30 * 60000);
  return {
    id: active?.id,
    mode: active?.mode || 'countdown',
    minutes: String(active?.minutes || 30),
    date: active?.date || localDate(next),
    time: active?.time || localTime(next),
    edited: false,
  };
}
function sleepPlan() {
  const { mode, minutes, date, time } = sleepDraft;
  if (mode === 'countdown') {
    if (!/^\d+$/.test(minutes) || +minutes < 1 || +minutes > 1440)
      return { error: tr('请输入 1 到 1440 之间的整数。', 'Enter a whole number from 1 to 1440.') };
    return { when: new Date(Date.now() + minutes * 60000), request: { mode, minutes: +minutes } };
  }
  const day = mode === 'once' ? date : localDate(new Date());
  const when = new Date(`${day}T${time}`);
  if (mode === 'daily' && when.getTime() <= Date.now()) when.setDate(when.getDate() + 1);
  if (!Number.isFinite(when.getTime()) || localTime(when) !== time)
    return { error: tr('请选择有效的本地时间。', 'Choose a valid local time.') };
  if (when.getTime() <= Date.now())
    return { error: tr('请选择未来的日期和时间。', 'Choose a date and time in the future.') };
  return { when, request: mode === 'once' ? { mode, date, time } : { mode, time } };
}
function sleepScene() {
  return `<svg class="sleep-scene" aria-hidden="true" viewBox="0 0 400 160" preserveAspectRatio="xMaxYMid slice">
    <defs>
      <radialGradient id="moon-glow"><stop stop-color="#f0fbcb" stop-opacity=".3"/><stop offset="1" stop-color="#64caaf" stop-opacity="0"/></radialGradient>
      <linearGradient id="night-lake" x2="0" y2="1"><stop stop-color="#4ba69d"/><stop offset="1" stop-color="#16425c"/></linearGradient>
    </defs>
    <circle cx="280" cy="52" r="98" fill="url(#moon-glow)"/>
    <g fill="#e4ffed">
      <path d="M269 31a24 24 0 1 0 35 27 23 23 0 0 1-35-27Z" fill="#fff3c8"/>
      <path d="M298 24l1.3 5.4L304 31l-4.7 1.6L298 38l-1.3-5.4L292 31l4.7-1.6zM196 63l1 4 4 1-4 1-1 4-1-4-4-1 4-1z"/>
      <circle cx="352" cy="23" r="1.4"/><circle cx="231" cy="20" r="1"/><circle cx="319" cy="57" r="1"/>
      <circle cx="127" cy="38" r="1"/><circle cx="194" cy="17" r="1"/><circle cx="151" cy="83" r="1.2"/>
      <circle cx="238" cy="67" r="1.4"/><circle cx="366" cy="48" r="1"/><circle cx="168" cy="48" r="1"/>
    </g>
    <path d="M0 102L64 79Q83 70 123 95T198 92Q230 75 255 93T304 92L367 60L400 73V160H0Z" fill="#43878f"/>
    <path d="M0 116L94 93Q113 86 161 107L250 118L316 98L379 71L400 78V160H0Z" fill="#286574"/>
    <path d="M0 111H400V160H0Z" fill="url(#night-lake)"/>
    <path d="M238 113h67m-48 4h29m-43 4h47m-21 5h17m-32 6h25" stroke="#d7f0cb" stroke-linecap="round" opacity=".48"/>
    <path d="M0 160V73Q81 67 141 110T225 135L170 160ZM400 160H254L315 132Q329 128 310 124L286 119Q332 112 355 95L400 74Z" fill="#144456"/>
    <path d="M0 160V99Q88 92 126 129T276 160ZM400 160H298Q355 142 366 126T400 106Z" fill="#0c3145"/>
  </svg>`;
}
function renderSleepPage() {
  const reset = !sleepDraft || (!sleepDraft.edited && sleepDraft.id !== system.sleep?.id);
  if (reset) sleepDraft = newSleepDraft();
  // Keep the input elements themselves alive through slow display scans so even
  // a partially edited date field keeps its current segment and focus.
  if (reset || $('#sleepPage')?.lang !== document.documentElement.lang) {
    const fields = sleepDraft;
    const mode = (v, glyph) => `<button data-a="sleep-mode" data-v="${v}">${icon(glyph, 16)}${sleepLabel(v)}</button>`;
    main.innerHTML = `<section id="sleepPage" lang="${document.documentElement.lang}">
      <div class="between sleep-heading"><h1>${tr('睡眠定时', 'Sleep timer')}</h1>
        <button class="btn danger" data-a="cancel-sleep">${tr('取消定时', 'Cancel timer')}</button>
      </div>
      <div class="sleep-hero">
        ${sleepScene()}
        <div class="sleep-summary">
          <span id="sleepLabel"></span>
          <div id="sleepClock" role="timer" aria-live="off"></div>
          <span id="sleepDetail"></span>
        </div>
      </div>
      <fieldset class="sleep-config card">
        <div class="segment" role="group" aria-label="${tr('定时方式', 'Timer mode')}">
          ${mode('countdown', 'timer')}${mode('once', 'calendar')}${mode('daily', 'repeat')}
        </div>
        <div class="between sleep-inputs" id="sleepDuration">
          <div class="flex">${[15, 30, 60, 120].map((v) =>
            `<button class="btn" data-a="sleep-preset" data-v="${v}">${v < 60 ? tr(v + ' 分钟', v + ' min') : tr(v / 60 + ' 小时', v / 60 + ' hr')}</button>`,
          ).join('')}</div>
          <label class="flex"><input id="sleepMinutes" data-sleep-field="minutes" type="number" min="1" max="1440" step="1" value="${esc(fields.minutes)}" aria-label="${tr('自定义分钟数', 'Custom minutes')}">${tr('分钟', 'min')}</label>
        </div>
        <div class="flex sleep-inputs" id="sleepSchedule">
          <label class="flex" id="sleepDay">${tr('日期', 'Date')}<input type="date" id="sleepDate" data-sleep-field="date" min="${localDate(new Date())}" value="${esc(fields.date)}"></label>
          <label class="flex"><span id="sleepTimeLabel"></span><input type="time" id="sleepTime" lang="en-GB" data-sleep-field="time" value="${esc(fields.time)}"></label>
        </div>
        <div class="between sleep-apply">
          <span class="sub" id="sleepPlan" role="status"></span>
          <button class="btn primary" data-a="schedule-sleep"></button>
        </div>
      </fieldset>
      <div class="sleep-note">${icon('info',16)}
        <p>${tr('到时整台 Mac 会进入睡眠，提前 30 秒提醒。可以关闭窗口，请保持 LumaDesk 运行。', 'Your Mac will sleep at the scheduled time. You’ll get a 30-second warning. You can close this window, but keep LumaDesk running.')}</p>
      </div>
    </section>`;
  }
  updateSleepPage();
  sleepClockInterval = setInterval(updateSleepClock, 1000);
}
function updateSleepPage() {
  const active = system.sleep;
  const { mode, minutes } = sleepDraft;
  const countdown = mode === 'countdown';
  $('.sleep-config').disabled = sleepPending;
  const cancel = $('[data-a=cancel-sleep]');
  cancel.hidden = !active;
  cancel.disabled = sleepPending;
  for (const option of main.querySelectorAll('[data-a=sleep-mode], [data-a=sleep-preset]')) {
    const selected = option.dataset.v === (option.dataset.a === 'sleep-mode' ? mode : minutes);
    option.classList.toggle('on', selected);
    option.setAttribute('aria-pressed', String(selected));
  }
  $('#sleepDuration').hidden = !countdown;
  $('#sleepSchedule').hidden = countdown;
  $('#sleepDay').hidden = mode !== 'once';
  $('#sleepTimeLabel').textContent = mode === 'daily' ? tr('每天', 'Every day at') : tr('时间', 'Time');
  $('#sleepLabel').textContent = active ? tr('距离睡眠还有', 'Time until sleep') : tr('预计睡眠时间', 'Sleep time preview');
  $('[data-a=schedule-sleep]').textContent = sleepPending
    ? tr('正在更新…', 'Updating…')
    : active ? tr('替换定时', 'Replace timer')
    : countdown ? tr('开始倒计时', 'Start countdown') : tr('设定睡眠', 'Schedule sleep');
  updateSleepClock();
}
function updateSleepClock() {
  if (page !== 'sleep' || !$('#sleepPage')) return;
  const active = system.sleep;
  const { when, error } = sleepPlan();
  const target = active ? new Date(active.at) : when;
  const parts = (date) => `${sleepDay(date)} ${localTime(date)}`;
  const seconds = active ? Math.max(0, Math.ceil((active.at - Date.now()) / 1000)) : 0;
  const remaining = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, seconds % 60]
    .map(twoDigits).join(':');
  const clock = active ? remaining : when ? localTime(when) : '––:––';
  const detail = active ? `${parts(target)} · ${sleepLabel(active.mode)}`
    : when ? `${sleepDay(when)} · ${tr('尚未开启', 'Not scheduled')}` : tr('尚未开启', 'Not scheduled');
  const plan = $('#sleepPlan');
  const preview = error || (sleepDraft.mode === 'daily'
    ? tr(`每天 ${localTime(when)} 让 Mac 睡眠`, `Sleep daily at ${localTime(when)}`)
    : tr(`${parts(when)} 让 Mac 睡眠`, `Mac sleeps ${sleepDay(when).toLowerCase()} at ${localTime(when)}`));
  if ($('#sleepClock').textContent !== clock) $('#sleepClock').textContent = clock;
  if ($('#sleepDetail').textContent !== detail) $('#sleepDetail').textContent = detail;
  if (plan.textContent !== preview) plan.textContent = preview;
  plan.classList.toggle('danger', !!error);
  $('[data-a=schedule-sleep]').disabled = sleepPending || !!error;
}
window.sleepTimerChanged = (prefs) => {
  if ((prefs.sleepRevision ?? -1) < (system.sleepRevision ?? -1)) return;
  setSystem(prefs);
  const indicator = $('#sleepIndicator');
  if (indicator) indicator.hidden = !system.sleep;
  if (page === 'sleep' && $('#sleepPage')) render();
};
async function saveSleep(cancel) {
  if (page !== 'sleep' || sleepPending) return;
  const { request } = sleepPlan();
  const active = system.sleep;
  if (cancel ? !active : !request) return;
  sleepPending = true;
  updateSleepPage();
  try {
    const prefs = cancel
      ? await cmd('cancelSleep', { id: active.id })
      : await cmd('scheduleSleep', active ? { ...request, replaceId: active.id } : request);
    sleepDraft.edited = false;
    window.sleepTimerChanged(prefs);
  } catch (err) {
    report(err);
  } finally {
    sleepPending = false;
    if (page === 'sleep') updateSleepPage();
  }
}
function settings() {
  const choices = [
    ['system', tr('跟随系统', 'Follow System')],
    ['zh-Hans', '简体中文'],
    ['en', 'English'],
  ];
  const language = system.language || 'system';
  return `<div class="tools"><h1>${tr('设置与快捷键', 'Settings & Shortcuts')}</h1>
 <div class="card"><div class="setting">
  <label for="language"><strong>Language / 语言</strong></label>
  <select id="language" ${changingLanguage ? 'disabled' : ''}>
   ${choices.map(([value, label]) => `<option value="${value}" ${language === value ? 'selected' : ''}>${label}</option>`).join('')}
  </select>
 </div></div>
 <p>${tr('快捷键作用于左侧最近选中的显示器。关闭主窗口后，仍然可以从菜单栏操作。', 'Shortcuts control the last display selected in the sidebar. The menu bar stays available when you close this window.')}</p>
 <div class="section"><h2>${tr('本次运行', 'This Session')}</h2></div>
 <div class="card">
 ${setting(tr('全局快捷键', 'Global shortcuts'), tr('若其他软件已占用相同按键，开启会失败。', 'Shortcuts already used by another app can’t be enabled.'), toggle('hotkeys', system.hotkeys, tr('全局快捷键', 'Global shortcuts')))}
 ${setting(tr('硬件亮度', 'Hardware brightness'), tr('每次调整 5%', 'Adjust by 5% per press.'), '<b>⌃ ⌥ ↑ &nbsp; / &nbsp; ⌃ ⌥ ↓</b>')}
 ${setting(tr('外屏音量', 'Monitor volume'), tr('适用于支持音量控制的 DDC/CI 设备', 'For DDC/CI monitors with volume control.'), '<b>⌃ ⌥ → &nbsp; / &nbsp; ⌃ ⌥ ←</b>')}
 ${setting(tr('保持屏幕常亮', 'Keep displays awake'), tr('防止空闲时显示器自动休眠', 'Prevent display sleep while idle.'), toggle('awake', system.awake, tr('保持屏幕常亮', 'Keep displays awake')))}
 ${setting(tr('多屏亮度同步', 'Sync brightness'), tr('调整一台时同步其他实体屏的硬件亮度', 'Match hardware brightness across physical displays.'), toggle('sync', state.sync, tr('多屏亮度同步', 'Sync brightness')))}
 </div><div class="section"><h2>${tr('关于 LumaDesk', 'About LumaDesk')}</h2><span class="sub">0.8.0 · ${tr('Apple 芯片', 'Apple silicon')}</span></div>
 <div class="card">${setting(tr('本地存储', 'Local storage'), tr('色彩预设与模式收藏仅保存在本机的用户资料库中。', 'Color presets and favorite modes stay in your Library folder on this Mac.'), '')}
 ${setting(tr('硬件兼容性', 'Hardware compatibility'), tr('部分扩展坞或线缆不支持 DDC/CI。避免同时使用多个显示器控制工具。', 'Some docks and cables block DDC/CI. Use one display utility at a time.'), '')}</div></div>`;
}
function render() {
  layoutDrag = null;
  if (layoutUndo && layoutUndo.after !== JSON.stringify(layoutSnapshot())) layoutUndo = null;
  if (!d && page === 'device') page = 'arrange';
  syncSecondaryMenu();
  renderSide();
  clearInterval(sleepClockInterval);
  if (page === 'sleep') {
    renderSleepPage();
    return;
  }
  const rgb = $('#rgb')?.open;
  main.innerHTML =
    roleBar() +
    (layoutError
      ? `<div role="alert" class="layout-error">${esc(layoutError)} <button class="flat" data-a="refresh-layout">${tr('重新检测', 'Rescan')}</button></div>`
      : '') +
    (page === 'settings'
      ? settings()
      : page === 'arrange'
        ? arrange()
        : header() + ({ light, modes, info, sound }[tab] || light)());
  if (rgb && $('#rgb')) $('#rgb').open = true;
}
function modal(title, content, button, run, danger = false) {
  if (dialog.open) dialog.close();
  dialog.innerHTML = `<h2>${esc(title)}</h2>${content}<p id="problem" class="danger"></p>
 <div class="actions"><button class="btn" id="cancel">${tr('取消', 'Cancel')}</button><button id="ok" class="btn ${danger ? 'danger' : 'primary'}">${esc(button)}</button></div>`;
  dialog.showModal();
  $('#cancel').onclick = () => dialog.close();
  $('#ok').onclick = async () => {
    const ok = $('#ok');
    ok.disabled = true;
    try {
      await run();
      if (ok === $('#ok')) dialog.close();
    } catch (e) {
      $('#problem').textContent = e.message || String(e);
      ok.disabled = false;
    }
  };
}
function createVirtual() {
  modal(
    tr('新建虚拟屏', 'New Virtual Display'),
    `<p>${tr('输入桌面逻辑尺寸。虚拟屏以 60 Hz 运行，退出应用时自动移除。', 'Enter the desktop size in points. The virtual display runs at 60 Hz and is removed when you quit.')}</p>
 <div class="flex"><input id="vw" aria-label="${tr('宽度', 'Width')}" type="number" min="480" value="1920"><span style="margin-top:12px">×</span><input id="vh" aria-label="${tr('高度', 'Height')}" type="number" min="320" value="1080"></div>
 <div class="setting"><label><input id="dpi" type="checkbox" checked> ${tr('HiDPI 双倍渲染', 'HiDPI (2× rendering)')}</label><span class="sub" id="virtualSize"></span></div>
 <p>${tr('使用系统的非公开接口。开启后桌面排列可能变化。', 'This uses a private macOS interface and may change your display arrangement.')}</p>`,
    tr('创建', 'Create'),
    async () => {
      const id = await cmd('virtual', {
        w: +$('#vw').value,
        h: +$('#vh').value,
        retina: $('#dpi').checked,
      });
      page = 'device';
      tab = 'info';
      await new Promise((r) => setTimeout(r, 400));
      await refresh(id);
    },
  );
  const update = () => {
    const n = $('#dpi').checked ? 2 : 1;
    $('#virtualSize').textContent =
      `${$('#vw').value * n} × ${$('#vh').value * n} ${tr('像素', 'pixels')}`;
  };
  ['vw', 'vh', 'dpi'].forEach((k) => ($('#' + k).oninput = update));
  update();
}
function trial(status) {
  if (status.notice) toast(status.notice);
  if (status.remaining == null) {
    if (trialTimer) {
      clearInterval(trialTimer);
      trialTimer = 0;
      dialog.close();
    }
    return;
  }
  if (trialTimer) return;
  dialog.innerHTML = `<h2>${tr('保留新的显示模式？', 'Keep this display mode?')}</h2><p id="time"></p><div class="actions"><button id="undo" class="btn">${tr('立即还原', 'Revert Now')}</button><button id="keep" class="btn primary">${tr('保留', 'Keep')}</button></div>`;
  dialog.showModal();
  const update = (t) => {
    const n = Math.ceil(t / 1000);
    $('#time').textContent = tr(
      `${n} 秒内未确认会自动还原。`,
      `Reverting in ${n} ${n === 1 ? 'second' : 'seconds'} unless you choose Keep.`,
    );
  };
  update(status.remaining);
  const finish = async (op) => {
    clearInterval(trialTimer);
    trialTimer = 0;
    dialog.close();
    try {
      const r = await cmd(op);
      if (r.notice) toast(r.notice);
    } finally {
      await refresh();
    }
  };
  $('#keep').onclick = () => finish('confirm').catch(report);
  $('#undo').onclick = () => finish('revert').catch(report);
  trialTimer = setInterval(async () => {
    try {
      const r = await cmd('status');
      if (!trialTimer) return;
      if (r.remaining == null) {
        trial(r);
        await refresh();
      } else update(r.remaining);
    } catch (e) {
      report(e);
    }
  }, 400);
  syncSecondaryMenu();
}
dialog.addEventListener('cancel', (e) => {
  if (trialTimer) {
    e.preventDefault();
    $('#undo').click();
  }
});

async function select(x) {
  const token = ++scan;
  d = x;
  hw = null;
  if (tab === 'sound' && (x?.builtin || x?.virtual)) tab = 'light';
  render();
  if (!x) return;
  await target('select', { label: name(x) }, x);
  if (token !== scan) return;
  const hardware = await target('inspect', {}, x);
  if (token !== scan) return;
  hw = hardware;
  if (page === 'device' && ['light', 'sound'].includes(tab)) render();
}
async function refresh(wanted, checkingPower = false) {
  if (switching && !checkingPower) {
    pendingRescan = true;
    return;
  }
  const token = ++scan;
  const [list, prefs] = await Promise.all([cmd('list'), cmd('settings')]);
  if (token !== scan) return;
  state = list;
  setSystem(prefs);
  if (list.warning) toast(list.warning);
  const pick =
    state.displays.find((x) =>
      wanted != null ? x.id === wanted : x.uuid === d?.uuid && x.id === d?.id,
    ) ||
    (!d && page === 'arrange' && state.displays.find((s) => !s.main && !s.mirror && !s.virtual)) ||
    state.displays[0];
  if (dialog.open && !trialTimer && d && !list.displays.some((x) => x.uuid === d.uuid && x.id === d.id))
    dialog.close();
  trial(state.trial);
  if (checkingPower) select(pick).catch(report);
  else await select(pick);
  if (!ready) {
    ready = true;
    await cmd('ready');
  }
}
window.rescan = () => refresh().catch(report);
window.powerChanged = () => {
  menuKey = '';
  return window.rescan();
};
// Recheck the target after a popover selection. An ID alone can be reused on hotplug.
window.openFromMenu = async ({ page: dest, id, uuid, mode }) => {
  if (dialog.open || switching || trialTimer) return;
  try {
    const devicePage = ['light', 'sound', 'modes', 'info'].includes(dest);
    if (!devicePage && !['arrange', 'settings', 'sleep', 'virtual'].includes(dest)) return;
    page = devicePage ? 'device' : dest === 'virtual' ? 'arrange' : dest;
    if (devicePage) tab = dest;
    if (uuid && state.displays.some((s) => s.uuid === uuid && !s.main && !s.virtual))
      secondaryUuid = uuid;
    main.scrollTop = 0;
    filter = 'all';
    query = layoutError = powerError = roleError = '';
    render();
    await refresh(id);
    if (dialog.open || switching || trialTimer) return;
    if (uuid && (d?.id !== id || d?.uuid !== uuid))
      throw Error(tr('显示器已变更，请重新选择', 'The display changed. Select it again.'));
    if (dest === 'virtual') return createVirtual();
    if (dest !== 'modes' || mode == null) return;
    if (!uuid || !d.modes.some((m) => m.id === mode))
      throw Error(
        tr('显示模式已失效，请重新选择', 'This mode is no longer available. Choose another mode.'),
      );
    trial(await target('mode', { mode }, d));
  } catch (e) {
    report(e);
  }
};
window.toggleSystem = async (k) => {
  try {
    if (k === 'sync') state.sync = await cmd('sync', { value: !state.sync });
    else setSystem(await cmd(k, { value: !system[k] }));
    render();
  } catch (e) {
    report(e);
  }
};
window.shortcut = async (i) => {
  try {
    const key = i < 2 ? 'brightness' : 'volume',
      delta = i % 2 === 0 ? 5 : -5;
    const value = await cmd('step', { key, delta });
    if (d?.id === value.id && hw) {
      hw[key] = value.value;
      if (page === 'device' && ['light', 'sound'].includes(tab)) render();
    }
    toast(
      value.errors.length
        ? value.errors.join(tr('，', ' · '))
        : `${value.name} · ${key === 'brightness' ? tr('亮度', 'Brightness') : tr('音量', 'Volume')} ${value.value}%`,
    );
  } catch (e) {
    report(e);
  }
};
async function tone(t, x = d) {
  await target('tone', { tone: t }, x);
  if (x === d) {
    d.tone = t;
    render();
  }
}
async function hardware(key, value, x = d) {
  const r = await target('hardware', { key, value }, x);
  if (r.errors.length) toast(r.errors.join(tr('，', ' · ')));
  if (x === d && hw) {
    hw[key] = value;
    if (key === 'mute' || key === 'input') render();
    if (!x.builtin && key !== 'input') {
      clearTimeout(checkTimer);
      checkTimer = setTimeout(async () => {
        try {
          const n = await target('inspect', {}, x);
          if (x !== d || hw[key] !== value) return;
          if (n[key] != null && Math.abs(n[key] - value) > (key === 'mute' ? 0 : 1))
            toast(
              tr(
                '显示器返回的数值与请求不同，已按实际值更新。',
                'The display reported a different value. Its current value is shown.',
              ),
            );
          hw = n;
          if (page === 'device' && ['light', 'sound'].includes(tab) && !dragging) render();
        } catch (e) {
          report(e);
        }
      }, 550);
    }
  }
}
// Keep the initial pixel-to-desktop transform for the whole gesture. The
// preview itself refits the space as the monitors change sides.
main.addEventListener('pointerdown', (e) => {
  const tile = e.target.closest('.map.movable [data-a="focus"]');
  if (!tile || layoutDrag || switching || trialTimer || e.button !== 0 || !e.isPrimary) return;
  const screens = state.displays.filter((x) => !x.mirror);
  const screen = screens.find((x) => x.id === +tile.dataset.v);
  const scale = tile.ownerSVGElement.getScreenCTM()?.a * mapGeometry(screens).scale;
  if (!screen || !(scale > 0) || screens.length < 2) return;
  layoutDrag = {
    container: tile.closest('.map'),
    screen,
    screens,
    scale,
    pointer: e.pointerId,
    left: e.clientX,
    top: e.clientY,
  };
});
function previewDrop(e) {
  const drag = layoutDrag;
  if (!drag || drag.pointer !== e.pointerId) return;
  const { left, top, container, screen, screens, scale } = drag;
  const dx = e.clientX - left,
    dy = e.clientY - top;
  if (!drag.moved) {
    if (Math.hypot(dx, dy) < 5) return;
    drag.moved = true;
    container.setPointerCapture(e.pointerId);
    container.classList.add('moving');
  }
  const pos =
    Math.hypot(dx, dy) < 5
      ? { x: screen.x, y: screen.y }
      : snapPosition(screens, screen.id, screen.x + dx / scale, screen.y + dy / scale, 8 / scale);
  const tag = container.querySelector('.drag-tag');
  tag.hidden = false;
  tag.textContent = name(screen);
  tag.style.left = Math.min(window.innerWidth - tag.offsetWidth - 5, e.clientX + 12) + 'px';
  tag.style.top = Math.min(window.innerHeight - 36, e.clientY + 12) + 'px';
  if (!pos || (pos.x === drag.position?.x && pos.y === drag.position?.y)) return;
  drag.position = pos;
  const preview = screens.map((s) => (s === screen ? { ...s, ...pos } : s));
  container.querySelector('.tiles').innerHTML = mapTiles(preview, screen.id);
  $('#layoutHint').textContent = screen.main
    ? tr(
        '保留主屏身份，移动其他屏幕的相对位置。松开应用，Esc 取消。',
        'The main display stays main. Release to move the others, or press Esc to cancel.',
      )
    : tr(
        `位置 (${pos.x}, ${pos.y})　松开应用，Esc 取消`,
        `Position (${pos.x}, ${pos.y}) · Release to apply or press Esc to cancel`,
      );
}
function endDrop(commit) {
  const drag = layoutDrag;
  layoutDrag = null;
  if (!drag?.moved) return;
  const { container, screen, position, pointer } = drag;
  if (container.hasPointerCapture(pointer)) container.releasePointerCapture(pointer);
  if (commit && position && (position.x !== screen.x || position.y !== screen.y)) {
    applyDrop(screen, position)?.catch(report);
  } else render();
}
window.addEventListener('pointermove', previewDrop);
window.addEventListener('pointerup', (e) => {
  if (layoutDrag?.pointer !== e.pointerId) return;
  if (layoutDrag.moved) previewDrop(e);
  endDrop(true);
});
for (const event of ['pointercancel', 'lostpointercapture']) {
  window.addEventListener(event, (e) => {
    if (layoutDrag?.pointer === e.pointerId) endDrop(false);
  });
}
window.addEventListener('blur', () => endDrop(false));
window.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && layoutDrag) {
    e.preventDefault();
    endDrop(false);
  } else if ((e.key === 'Enter' || e.key === ' ') && e.target.closest?.('.map [data-a="focus"]')) {
    e.preventDefault();
    act(e.target.closest('[data-a="focus"]')).catch(report);
  }
});

let dragging = false,
  checkTimer;
main.addEventListener('input', (e) => {
  const el = e.target;
  if (el.dataset.sleepField) {
    sleepDraft[el.dataset.sleepField] = el.value;
    sleepDraft.edited = true;
    updateSleepPage();
    return;
  }
  if (el.id === 'query') {
    query = el.value;
    $('.modebox').innerHTML = modeRows();
    return;
  }
  const k = el.dataset.control;
  if (!k) return;
  dragging = true;
  clearTimeout(checkTimer);
  el.style.setProperty('--p', ((+el.value - el.min) / (el.max - el.min)) * 100 + '%');
  el.nextElementSibling.textContent = el.value + (k === 'kelvin' ? ' K' : '%');
});
main.addEventListener('pointerup', () => {
  dragging = false;
});
main.addEventListener('change', async (e) => {
  const el = e.target,
    k = el.dataset.control,
    val = +el.value,
    x = d;
  try {
    if (el.id === 'language') {
      await changeLanguage(el.value);
    } else if (k) {
      dragging = false;
      if (['contrast', 'volume', 'brightness'].includes(k)) await hardware(k, val);
      else {
        const t = { ...x.tone, rgb: [...x.tone.rgb] };
        if (k.startsWith('rgb')) t.rgb[+k[3]] = val;
        else t[k] = val;
        await tone(t, x);
      }
    } else if (el.id === 'desktopMode') {
      await setDesktopMode(el.value);
    } else if (el.id === 'primary' || el.id === 'secondary') {
      await chooseRole(el.id, el.value);
    } else if (el.id === 'layoutTarget') {
      const screen = state.displays.find((s) => s.id === val);
      if (!switching) {
        if (screen && !screen.main && !screen.virtual) {
          secondaryUuid = screen.uuid;
          powerError = '';
        }
        await select(screen);
      }
    } else if (el.id === 'inputSource') {
      el.value = hw.input;
      modal(
        tr(`切换到 ${inputs[val]}？`, `Switch to ${inputs[val]}?`),
        `<p>${tr('连接可能立即中断。请先确认目标设备已连接，并确保可以通过显示器实体按键切回。', 'Video may stop immediately. Make sure the other device is connected and you can switch back using the monitor’s buttons.')}</p>`,
        tr('切换输入源', 'Switch Input'),
        async () => {
          await hardware('input', val, x);
          toast(tr('已发送输入源切换指令。', 'Input change requested.'));
        },
        true,
      );
    } else if (el.classList.contains('rate')) {
      const row = el.closest('.mode-row'),
        star = row.querySelector('[data-a=favorite]'),
        btn = row.querySelector('[data-a=try]');
      const m = d.modes.find((item) => item.id === val);
      const on = state.library.favorites[d.uuid]?.includes(m.key);
      star.classList.toggle('on', !!on);
      star.innerHTML = icon('star', 17, on);
      btn.disabled = val === d.current.id || !!d.mirror;
      btn.textContent = val === d.current.id ? tr('当前', 'Current') : tr('试用', 'Try');
    }
  } catch (err) {
    render();
    report(err);
  }
});
async function act(btn) {
  const a = btn.dataset.a,
    v = btn.dataset.v,
    x = d;
  const item = () => state.displays.find((s) => s.id === +v);
  const profile = Object.keys(state.library.presets)[+v];
  if (a === 'extend' || a === 'duplicate') return setDesktopMode(a);
  if (a === 'undo-drop' && layoutUndo) {
    const undo = layoutUndo;
    const screen = state.displays.find((s) => s.uuid === undo.uuid);
    if (screen && undo.after === JSON.stringify(layoutSnapshot())) {
      await applyDrop(screen, undo.position);
      if (!layoutError) {
        layoutUndo = null;
        render();
      }
    }
    return;
  }
  if (a === 'swap-roles') {
    const { swap, pick } = roleChoices();
    if (swap && !dialog.open) return changeScreens('main', pick);
    return;
  }
  if (a === 'secondary-toggle') return switchScreen();
  if (a === 'reconnect') return switchScreen(btn.dataset.uuid);
  if (a === 'sleep') {
    page = 'sleep';
    main.scrollTop = 0;
    render();
    return;
  }
  if (a === 'sleep-mode' || a === 'sleep-preset') {
    if (sleepPending) return;
    sleepDraft.edited = true;
    if (a === 'sleep-mode') sleepDraft.mode = v;
    else {
      sleepDraft.minutes = v;
      $('#sleepMinutes').value = v;
    }
    updateSleepPage();
    return;
  }
  if (a === 'cancel-sleep' || a === 'schedule-sleep') return saveSleep(a === 'cancel-sleep');
  if (switching && !['awake', 'tab', 'arrange', 'settings'].includes(a)) return;
  if (a === 'device' || a === 'focus') {
    if (a === 'device') {
      page = 'device';
      tab = 'light';
      main.scrollTop = 0;
    }
    query = '';
    filter = 'all';
    const screen = item();
    if (screen && !screen.main && !screen.virtual && secondaryUuid !== screen.uuid) {
      secondaryUuid = screen.uuid;
      powerError = '';
    }
    await select(screen);
    return;
  }
  if (['refresh', 'power-refresh', 'refresh-roles', 'refresh-layout'].includes(a)) {
    layoutError = roleError = powerError = '';
    await refresh();
    toast(tr('已重新检测显示器', 'Displays refreshed.'));
    return;
  }
  if (a === 'arrange' || a === 'settings') {
    page = a;
    main.scrollTop = 0;
    render();
    return;
  }
  if (a === 'tab') {
    tab = v;
    main.scrollTop = 0;
    render();
    return;
  }
  if (['sync', 'awake', 'hotkeys'].includes(a)) return window.toggleSystem(a);
  if (a === 'pip') return cmd('pip');
  if (a === 'edid') {
    if (await target('edid')) toast(tr('已导出显示器 EDID', 'Display EDID exported.'));
    return;
  }
  if (a === 'virtual') return createVirtual();
  if (a === 'apply' || a === 'custom' || a === 'reset') {
    await tone(
      a === 'apply' ? favorites[+v][1] : a === 'custom' ? state.library.presets[profile] : neutral,
    );
    return;
  }
  if (a === 'mute') return hardware('mute', hw.mute === 1 ? 2 : 1);
  if (a === 'filter') {
    filter = v;
    render();
    return;
  }
  if (a === 'favorite' || a === 'try') {
    const box = $('.modebox'),
      scroll = box.scrollTop;
    const mode = +btn.closest('.mode-row').querySelector('.rate').value;
    if (a === 'favorite') {
      state.library = await target('favorite', { mode });
      if (filter === 'fav') {
        box.innerHTML = modeRows();
        box.scrollTop = scroll;
      } else
        btn
          .closest('.mode-row')
          .querySelector('.rate')
          .dispatchEvent(new Event('change', { bubbles: true }));
    } else {
      btn.disabled = true;
      try {
        trial(await target('mode', { mode }));
      } finally {
        btn.disabled = false;
      }
    }
    return;
  }
  if (a === 'icc') {
    const catalog = await target('profiles', {}, x);
    if (x !== d) return;
    modal(
      tr('颜色描述文件', 'Color Profile'),
      `<p>${tr(`正在使用 ${esc(catalog.current || '系统默认')}。`, `Currently using ${esc(catalog.current || 'System default')}.`)}</p>
   <select id="icc" style="margin:14px 0;width:100%;max-width:100%" aria-label="${tr('选择 ICC 描述文件', 'Choose an ICC profile')}">
   <option value="" disabled selected>${tr('选择新的描述文件', 'Choose a new profile')}</option>
   <option value="-1">${tr('恢复系统默认关联', 'Restore System Default')}</option>
   ${catalog.choices.map((s, i) => `<option value="${i}">${esc(s)}</option>`).join('')}</select>
   <p>${tr(`此操作修改「${esc(name(x))}」的系统颜色设置，退出 LumaDesk 后仍会生效。切换前将清除当前屏幕的临时调色。`, `This changes the macOS color profile for ${esc(name(x))} even after you quit. Switching profiles clears temporary color adjustments on this display.`)}</p>`,
      tr('应用到此屏幕', 'Apply to Display'),
      async () => {
        const v = $('#icc').value;
        if (v === '') throw new Error(tr('请选择描述文件', 'Choose a color profile.'));
        try {
          await target('profile', { name: v === '-1' ? null : catalog.choices[+v] }, x);
          toast(tr('已向系统提交颜色描述文件设置', 'Color profile sent to macOS.'));
        } finally {
          await refresh();
        }
      },
    );
    return;
  }
  if (a === 'save') {
    modal(
      tr('保存色彩预设', 'Save Color Preset'),
      `<p>${tr('包括软件亮度、色温和 RGB 增益。所有显示器都可以使用。', 'Save software brightness, color temperature, and RGB gain for use on any display.')}</p><input id="pname" maxlength="24" placeholder="${tr('预设名称', 'Preset name')}" aria-label="${tr('预设名称', 'Preset name')}">`,
      tr('保存', 'Save'),
      async () => {
        const name = $('#pname').value.trim();
        if (Object.hasOwn(state.library.presets, name))
          throw new Error(
            tr(
              '已有同名预设，请换个名称',
              'A preset with this name already exists. Choose another name.',
            ),
          );
        state.library = await target('preset', { name, tone: x.tone }, x);
        render();
      },
    );
    $('#pname').focus();
    $('#pname').onkeydown = (e) => {
      if (e.key === 'Enter' && !e.isComposing) $('#ok').click();
    };
    return;
  }
  if (a === 'delete') {
    modal(
      tr('删除预设？', 'Delete preset?'),
      `<p>${tr(`将移除「${esc(profile)}」，当前画面保持不变。`, `Delete “${esc(profile)}” and leave the current colors unchanged.`)}</p>`,
      tr('删除', 'Delete'),
      async () => {
        state.library = await target('delete', { name: profile }, x);
        render();
      },
      true,
    );
    return;
  }
  if (['remove', 'main', 'move', 'position'].includes(a)) {
    const t = state.displays.find((m) => m.main);
    let op = a,
      params = {};
    if (a === 'move') {
      const loc = [
        [-x.w, (t.h - x.h) / 2],
        [t.w, (t.h - x.h) / 2],
        [(t.w - x.w) / 2, -x.h],
        [(t.w - x.w) / 2, t.h],
      ][+v];
      params = { x: Math.round(loc[0]), y: Math.round(loc[1]) };
    }
    if (a === 'position') {
      op = 'move';
      params = { x: $('#posX').valueAsNumber, y: $('#posY').valueAsNumber };
    }
    const message = {
      remove: tr('移除虚拟屏', 'Remove Virtual Display'),
      main: tr('更换主屏', 'Change Main Display'),
      move: tr('移动副屏', 'Move Secondary Display'),
      position: tr('移动副屏', 'Move Secondary Display'),
    }[a];
    modal(
      message + tr('？', '?'),
      `<p>${tr(`将调整「${esc(name(x))}」，桌面窗口的位置可能发生变化。`, `Changing ${esc(name(x))} may move windows on your desktop.`)}</p>`,
      message,
      async () => {
        if (op === 'main') return changeScreens('main', x);
        await target(op, params, x);
        await new Promise((r) => setTimeout(r, 350));
        await refresh();
      },
      a === 'remove',
    );
  }
}
document.addEventListener('click', (e) => {
  const btn = e.target.closest('[data-a]');
  if (btn && !btn.disabled) act(btn).catch(report);
});
window.addEventListener('unhandledrejection', (e) => report(e.reason));
window.rescan();
