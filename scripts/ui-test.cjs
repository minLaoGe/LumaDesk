'use strict';
// Run with Node >=20, Playwright and a local Google Chrome. The isolated
// browser context has no network and all native commands end at mockDesk.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { chromium } = require('playwright');
const root = path.resolve(__dirname, '..');
const output = path.join(root, 'target');
const ui = (name) => fs.readFileSync(path.join(root, 'ui', name), 'utf8');
const html = ui('index.html')
  .replace('/*STYLE*/', () => ui('app.css'))
  .replace('/*SCRIPT*/', () => ui('layout.js') + '\n' + ui('app.js'));

function mode(id, w, h, scale = 2, hz = 60) {
  const pw = w * scale,
    ph = h * scale;
  return { id, w, h, pw, ph, hz, hidpi: scale > 1, key: [w, h, pw, ph, hz].join('-') };
}

function panel(id, name, modes, flags = {}) {
  const current = modes[0];
  return {
    id,
    uuid: 'mock-' + id,
    name,
    modes,
    current,
    w: current.w,
    h: current.h,
    x: 0,
    y: 0,
    main: false,
    builtin: false,
    virtual: false,
    mirror: null,
    tone: { dim: 100, kelvin: 6500, rgb: [100, 100, 100] },
    ...flags,
  };
}

function layoutSnapshot(screens) {
  return screens
    .map(({ id, uuid, x, y, w, h, main, mirror }) => ({ id, uuid, x, y, w, h, main, mirror }))
    .sort((a, b) => a.id - b.id);
}

function checkSnapped(moved, other, side) {
  const overlapX = Math.min(moved.x + moved.w, other.x + other.w) - Math.max(moved.x, other.x);
  const overlapY = Math.min(moved.y + moved.h, other.y + other.h) - Math.max(moved.y, other.y);
  const distance = {
    left: other.x - moved.x - moved.w,
    right: moved.x - other.x - other.w,
    up: other.y - moved.y - moved.h,
    down: moved.y - other.y - other.h,
  };
  assert.equal(distance[side], 0, 'expected exact edge contact on ' + side);
  assert.ok(
    (overlapX === 0 && overlapY > 0) || (overlapY === 0 && overlapX > 0),
    'desktop rectangles must share an edge without overlapping',
  );
}

function mockDesk() {
  const samsung = panel(
    2,
    'LU28R55',
    [
      mode(21, 1920, 1080),
      mode(22, 1920, 1080, 2, 30),
      mode(23, 3840, 2160, 1),
      mode(24, 2560, 1440),
      mode(25, 2304, 1296),
      mode(26, 2048, 1152),
      mode(27, 1920, 1080, 1),
      mode(28, 1600, 900),
      mode(29, 1280, 720),
    ],
    { main: true },
  );
  const internal = panel(1, 'Color LCD', [mode(11, 1728, 1117, 2, 0)], { builtin: true, x: 1920 });
  const displays = [samsung, internal];
  const suspended = [];
  const values = {
    1: { brightness: 61, errors: {} },
    2: { brightness: 73, contrast: 75, input: 17, mute: 2, volume: 36, errors: {} },
    3: { errors: {} },
  };
  const library = { presets: {}, favorites: { 'mock-2': [samsung.modes[3].key] } };
  const settings = { awake: false, hotkeys: false, language: 'system', locale: 'zh-Hans', sleep: null, sleepRevision: 0 };
  const calls = [];
  const mock = { calls, samsung, internal, displays, suspended, values, library, settings, fail: {}, issues: [] };
  const status = () => ({ remaining: mock.trial ? 15000 : null });
  const targeted = new Set([
    'select',
    'inspect',
    'hardware',
    'tone',
    'preset',
    'delete',
    'mode',
    'favorite',
    'main',
    'mirror',
    'move',
    'arrange',
    'disconnect',
    'reconnect',
    'remove',
    'profiles',
    'profile',
    'edid',
  ]);

  function request(p) {
    const { op, id, value } = p;
    calls.push(p);
    const d = (op === 'reconnect' ? suspended : displays).find((x) => x.id === id);
    if (targeted.has(op)) {
      assert.ok(d, 'unknown display');
      assert.equal(d.uuid, p.uuid, 'stale device identity');
    }
    if (op === 'main') {
      assert.ok(!d.main && !d.mirror, 'invalid primary display target');
    }
    if (op === 'arrange') {
      assert.ok(!d.mirror && Number.isInteger(p.x) && Number.isInteger(p.y));
      assert.deepEqual(
        [...p.screens].sort((a, b) => a.id - b.id),
        layoutSnapshot(displays),
      );
    }
    if (op === 'mirror') {
      assert.ok(!d.main, 'the main display may not be made a mirror follower');
      const source = displays.find((s) => s.main);
      assert.equal(p.source, d.mirror ? null : source.id);
      assert.equal(p.sourceUuid, d.mirror ? null : source.uuid);
    }
    if (op === 'disconnect') {
      // Check even rejected writes. The UI should never request the main screen.
      assert.ok(!d.main && !d.virtual && !d.mirror && !d.offReason, 'unsafe disconnect target');
      assert.ok(!displays.some((s) => s.mirror === d.id), 'cannot disable a mirror source');
      assert.ok(
        displays.some((s) => s.main && !s.virtual && !s.mirror),
        'no physical main screen',
      );
    }
    if (mock.fail[op]) return { ok: false, error: mock.fail[op] };
    // The system can accept a switch command but leave the display list unchanged.
    if (mock.ignore === op) return null;
    switch (op) {
      case 'language':
        assert.ok(['system', 'zh-Hans', 'en'].includes(value));
        settings.language = value;
        settings.locale = value === 'system' ? mock.systemLocale || 'zh-Hans' : value;
        return settings;
      case 'settings':
        return { ...settings };
      case 'scheduleSleep': {
        assert.equal(p.replaceId, settings.sleep?.id, 'must target the active timer on replacement');
        assert.ok(['countdown', 'once', 'daily'].includes(p.mode));
        const pad = (n) => String(n).padStart(2, '0');
        const now = new Date();
        const when = new Date(now);
        if (p.mode === 'countdown') {
          assert.ok(Number.isInteger(p.minutes) && p.minutes >= 1 && p.minutes <= 1440);
          when.setTime(now.getTime() + p.minutes * 60000);
        } else {
          assert.match(p.time, /^([01]\d|2[0-3]):[0-5]\d$/);
          if (p.mode === 'once') when.setTime(new Date(p.date + 'T' + p.time).getTime());
          else {
            assert.ok(!p.date);
            const [hour, minute] = p.time.split(':').map(Number);
            when.setHours(hour, minute, 0, 0);
            if (when <= now) when.setDate(now.getDate() + 1);
          }
          assert.ok(when > now);
        }
        settings.sleep = {
          id: 'sleep-' + ++settings.sleepRevision,
          mode: p.mode,
          minutes: p.minutes,
          date: [when.getFullYear(), pad(when.getMonth() + 1), pad(when.getDate())].join('-'),
          time: [pad(when.getHours()), pad(when.getMinutes())].join(':'),
          at: when.getTime(),
        };
        return { ...settings };
      }
      case 'cancelSleep':
        assert.ok(settings.sleep);
        assert.equal(id, settings.sleep.id);
        settings.sleep = null;
        settings.sleepRevision++;
        return { ...settings };
      case 'awake':
      case 'hotkeys':
        settings[op] = value;
        return settings;
      case 'sync':
        return (mock.sync = value);
      case 'secondaryMenu':
        assert.equal(typeof p.title, 'string');
        assert.ok(p.title.trim());
        assert.equal(typeof p.enabled, 'boolean');
        assert.equal(typeof p.on, 'boolean');
        return null;
      case 'ready':
      case 'pip':
        return null;
      case 'select':
        mock.selected = id;
        return null;
      case 'list':
        return {
          displays,
          suspended: suspended.map(({ id, uuid, name, builtin }) => ({ id, uuid, name, builtin })),
          sync: !!mock.sync,
          library,
          trial: status(),
        };
      case 'disconnect':
        displays.splice(displays.indexOf(d), 1);
        suspended.push(d);
        return null;
      case 'reconnect':
        suspended.splice(suspended.indexOf(d), 1);
        displays.push(d);
        return null;
      case 'inspect':
        return values[id];
      case 'profiles':
        return { current: '外屏示例', choices: ['显示器 P3', '测试<ICC>'] };
      case 'profile':
        return null;
      case 'edid':
        return true;
      case 'hardware':
        values[id][p.key] = value;
        return { errors: [], value, id, name: d.name };
      case 'step': {
        const selected = values[mock.selected];
        selected[p.key] += p.delta;
        return { id: mock.selected, name: 'mock', value: selected[p.key], errors: [] };
      }
      case 'tone':
        d.tone = p.tone;
        return null;
      case 'preset':
        library.presets[p.name] = p.tone;
        return library;
      case 'delete':
        delete library.presets[p.name];
        return library;
      case 'favorite': {
        const key = d.modes.find((m) => m.id === p.mode).key;
        const favs = (library.favorites[d.uuid] ||= []);
        if (favs.includes(key)) favs.splice(favs.indexOf(key), 1);
        else favs.push(key);
        return library;
      }
      case 'mode':
        assert.ok(!mock.trial);
        mock.trial = { d, old: d.current };
        d.current = d.modes.find((m) => m.id === p.mode);
        assert.ok(d.current, 'unknown mode');
        return status();
      case 'status':
        if (!mock.expire || !mock.trial) return status();
        mock.expire = false;
      // Simulate expiration in the Rust backend at the next poll.
      case 'revert':
        mock.trial.d.current = mock.trial.old;
        mock.trial = null;
        return { ...status(), notice: op === 'status' ? '试用结束，已还原' : null };
      case 'confirm':
        mock.trial = null;
        return status();
      case 'move':
        d.x = p.x;
        d.y = p.y;
        return null;
      case 'arrange':
        if (d.main) {
          for (const screen of displays) {
            if (screen.main || screen.mirror) continue;
            screen.x -= p.x;
            screen.y -= p.y;
          }
        } else {
          d.x = p.x;
          d.y = p.y;
        }
        return null;
      case 'main': {
        const { x, y } = d;
        for (const s of displays) {
          s.main = s === d;
          s.x -= x;
          s.y -= y;
        }
        return null;
      }
      case 'mirror':
        d.mirror = p.source;
        return null;
      case 'virtual':
        if (p.w < 480 || p.h < 320) return { ok: false, error: '虚拟屏尺寸无效' };
        displays.push(panel(3, '虚拟屏', [mode(31, p.w, p.h, p.retina ? 2 : 1)], { virtual: true }));
        return 3;
      case 'remove':
        assert.ok(d.virtual);
        displays.splice(displays.indexOf(d), 1);
        return null;
      default:
        throw Error('Unexpected operation ' + op);
    }
  }

  mock.dispatch = (p) => {
    try {
      const data = request(p);
      const result = data?.ok === false ? data : { ok: true, data };
      // The native bridge replies with either an NSDictionary or Rust JSON.
      const reply = [
        'awake',
        'hotkeys',
        'settings',
        'scheduleSleep',
        'cancelSleep',
        'language',
        'ready',
        'pip',
        'secondaryMenu',
      ].includes(p.op)
        ? result
        : JSON.stringify(result);
      // Hold an acknowledgement until the test has sent repeat clicks.
      return mock.hold?.op === p.op ? mock.hold.wait.then(() => reply) : reply;
    } catch (e) {
      mock.issues.push(e.message);
      return { ok: false, error: e.message };
    }
  };
  return mock;
}

async function run(browser, languages = false, sleep = false) {
  const mock = mockDesk();
  const context = await browser.newContext({
    viewport: { width: 890, height: 850 },
    deviceScaleFactor: 2,
    offline: true,
    locale: 'zh-CN',
    colorScheme: 'light',
    reducedMotion: 'reduce',
    acceptDownloads: false,
  });
  const page = await context.newPage();
  page.setDefaultTimeout(3000);
  page.on('pageerror', (e) => mock.issues.push(e.message));
  page.on('request', (request) => mock.issues.push('Unexpected request ' + request.url()));
  await page.exposeFunction('mockPostMessage', (p) => mock.dispatch(p));
  await page.evaluate(() => {
    window.webkit = { messageHandlers: { desk: { postMessage: window.mockPostMessage } } };
  });
  await page.setContent(sleep ? html.replace('/*START*/', 'sleep') : html);

  const el = (sel) => page.locator(sel);
  const button = (a, v) => el('[data-a="' + a + '"]' + (v == null ? '' : '[data-v="' + v + '"]'));
  const click = (a, v) => button(a, v).click();
  const tab = (v) => click('tab', v);
  const visible = (sel) => el(sel).waitFor({ state: 'visible' });
  const hidden = (sel) => el(sel).waitFor({ state: 'hidden' });
  const equals = async (sel, expected) =>
    assert.equal(await el(sel).inputValue(), String(expected), sel);
  const text = async (sel, expected) => assert.match(await el(sel).innerText(), expected, sel);
  const dismiss = async (id) => {
    await el('#' + id).click();
    await hidden('dialog');
  };
  const count = (op) => mock.calls.filter((c) => c.op === op).length;
  const last = (op) => mock.calls.findLast((c) => c.op === op);
  const awake = el('.head [data-a=awake]');
  const switchSelector = '.head [data-a=secondary-toggle][role=switch]';
  const secondary = el(switchSelector);
  const sideRestore = el('#side [data-a=reconnect]');
  const primaryPicker = el('.roles select#primary');
  const secondaryPicker = el('.roles select#secondary');
  const swap = el('.roles [data-a=swap-roles]');
  const writesToScreens = () => count('disconnect') + count('reconnect');
  const rescan = () => page.evaluate(() => window.rescan());
  const viaMenu = () => page.evaluate((expected) => window.manageSecondary(expected), last('secondaryMenu'));
  const openFromMenu = (request) => page.evaluate((p) => window.openFromMenu(p), request);
  const holdReply = async (op, whilePending) => {
    let release;
    const wait = new Promise((resolve) => {
      release = resolve;
    });
    mock.hold = { op, wait };
    try {
      await whilePending();
    } finally {
      release();
      delete mock.hold;
    }
  };
  const options = async (picker) =>
    picker.locator('option').evaluateAll((rows) => rows.map((row) => row.value).sort());
  const expectRoles = async (primary, target, canSwap = true) => {
    await visible('main > .roles:first-child select#primary');
    await visible('.roles select#secondary');
    await visible('.roles [data-a=swap-roles]' + (canSwap ? ':enabled' : ':disabled'));
    assert.equal(await el('.roles').count(), 1);
    await equals('#primary', primary.uuid);
    if (target) await equals('#secondary', target.uuid);
    assert.deepEqual(
      mock.displays.filter((s) => s.main),
      [primary],
    );
    await hidden('dialog');
  };
  const expectRoleLock = async () => {
    await visible('.roles [data-a=swap-roles]:disabled');
    assert.ok(await primaryPicker.isDisabled());
    assert.ok(await secondaryPicker.isDisabled());
    assert.ok(await secondary.isDisabled());
    assert.equal(last('secondaryMenu').enabled, false);
    await hidden('dialog');
  };
  const changeRoles = async (act, primary, target) => {
    const before = count('main');
    await act();
    await expectRoles(primary, target);
    assert.equal(count('main'), before + 1);
    expectTarget('main', primary);
    assert.ok(mock.calls.findLastIndex((p) => p.op === 'list') > mock.calls.indexOf(last('main')));
    await hidden('.role-error');
    assert.ok(last('secondaryMenu').title.includes(target.builtin ? '内建显示器' : target.name));
    assert.equal(last('secondaryMenu').on, true);
    assert.equal(last('secondaryMenu').enabled, true);
  };
  const expectSwitch = async (on) => {
    await visible(switchSelector + ':enabled[aria-checked="' + on + '"]');
    await hidden('dialog');
    assert.equal(await secondary.count(), 1);
    assert.equal(last('secondaryMenu').enabled, true, 'menu command disabled');
    assert.equal(last('secondaryMenu').on, on, 'menu check mark does not match switch');
  };
  const expectUnavailable = async () => {
    await visible(switchSelector + ':disabled');
    await visible('.power-note');
    await text('.power-note', /\S/);
    assert.equal(last('secondaryMenu').enabled, false);
    const before = writesToScreens();
    await viaMenu();
    await hidden('dialog');
    assert.equal(writesToScreens(), before, 'menu acted on an unavailable display');
  };
  const expectTarget = (op, screen) => {
    const { id, uuid } = last(op);
    assert.deepEqual({ id, uuid }, { id: screen.id, uuid: screen.uuid });
  };
  const desktopMode = el('select#desktopMode');
  const expectMode = async (mode) => {
    for (const key of ['extend', 'duplicate']) {
      await visible('[data-a=' + key + '][aria-pressed="' + (key === mode) + '"]');
    }
    await hidden('dialog');
  };
  const changeMode = async (mode, fromPanel = false) => {
    const before = count('mirror');
    if (fromPanel) await desktopMode.selectOption(mode);
    else await click(mode);
    const mirrored = mode === 'duplicate';
    await expectRoles(mock.samsung, mock.internal, !mirrored);
    assert.equal(count('mirror'), before + 1);
    expectTarget('mirror', mock.internal);
    assert.equal(mock.internal.mirror, mirrored ? mock.samsung.id : null);
    if (fromPanel) await equals('#desktopMode', mode);
    else await expectMode(mode);
  };
  const mapPanel = (d) => el('.map [data-a=focus][data-v="' + d.id + '"]');
  const mapBox = async (d) => {
    const box = await mapPanel(d).boundingBox();
    assert.ok(box && box.width && box.height, 'missing map entry ' + d.name);
    return { ...box, x: box.x + box.width / 2, y: box.y + box.height / 2 };
  };
  const dragPanel = async (moved, anchor, side, cancel) => {
    await el('.map').scrollIntoViewIfNeeded();
    const start = await mapBox(moved);
    const fixed = await mapBox(anchor);
    // Drop a little *inside* the other panel. The UI must produce an exact
    // shared edge from a real pointer gesture, without help from the mock.
    const [dx, dy] = { left: [-1, 0], right: [1, 0], up: [0, -1], down: [0, 1] }[side];
    const x = fixed.x + dx * (fixed.width + start.width) * 0.4;
    const y = fixed.y + dy * (fixed.height + start.height) * 0.4;
    const before = count('arrange');
    await page.mouse.move(start.x, start.y);
    await page.mouse.down();
    try {
      await page.mouse.move(x, y, { steps: 7 });
      await visible('.map.moving .drag-tag');
      assert.equal(count('arrange'), before, 'drag wrote positions before pointer release');
      if (cancel === 'escape') await page.keyboard.press('Escape');
      if (cancel === 'return') await page.mouse.move(start.x, start.y, { steps: 4 });
    } finally {
      await page.mouse.up();
    }
    await hidden('.map.moving');
    await hidden('dialog');
    if (cancel) {
      assert.equal(count('arrange'), before, 'cancelled or unchanged drag committed');
      return;
    }
    await visible('.roles [data-a=swap-roles]:enabled');
    assert.equal(count('arrange'), before + 1, 'expected one arrange for ' + side);
    expectTarget('arrange', moved);
    if (mock.fail.arrange || mock.ignore === 'arrange') return;
    checkSnapped(moved, anchor, side);
    assert.deepEqual([mock.samsung.x, mock.samsung.y], [0, 0]);
    const a = await mapBox(moved);
    const b = await mapBox(anchor);
    assert.ok(dx * (a.x - b.x) + dy * (a.y - b.y) > 0, 'map not redrawn on ' + side);
  };
  const screenshot = async (file) => {
    await page.mouse.move(1, 1);
    await page.screenshot({ path: path.join(output, file), animations: 'disabled' });
  };
  const passed = (label) => {
    assert.deepEqual(mock.issues, []);
    console.log('✓', label);
  };

  try {
    if (sleep) {
      await page.setViewportSize({ width: 890, height: 650 });
      const schedule = button('schedule-sleep');
      const cancel = button('cancel-sleep');
      const input = el('#sleepMinutes');
      const expectLayout = async () => {
        const issues = await page.evaluate(() =>
          [...document.querySelectorAll('main, aside, .sleep-inputs, button, #sleepPage')].filter(
            (e) => e.offsetWidth && (e.scrollWidth > e.clientWidth + 1 ||
              e.getBoundingClientRect().bottom > innerHeight + 1),
          ).map((e) => e.id || e.dataset.a || e.className || e.tagName));
        assert.deepEqual(issues, []);
      };
      await visible('#sleepPage');
      await text('h1', /睡眠定时/);
      await expectLayout();
      assert.ok(await cancel.isHidden());
      assert.equal(count('scheduleSleep'), 0);
      await equals('#sleepMinutes', 30);
      await screenshot('mock-sleep.png');
      for (const n of [15, 30, 60, 120]) {
        await click('sleep-preset', n);
        await equals('#sleepMinutes', n);
        assert.equal(await button('sleep-preset', n).getAttribute('aria-pressed'), 'true');
      }
      for (const n of ['', '0', '1.5', '-1', '1441']) {
        await input.fill(n);
        assert.ok(await schedule.isDisabled());
      }
      for (const n of ['1', '1440', '46']) {
        await input.fill(n);
        assert.ok(await schedule.isEnabled());
      }
      await rescan();
      await equals('#sleepMinutes', 46);
      assert.ok(await input.evaluate((e) => document.activeElement === e));
      await click('settings');
      await openFromMenu({ page: 'sleep' });
      await equals('#sleepMinutes', 46);
      assert.equal(count('scheduleSleep'), 0);
      passed('睡眠定时入口、预设和自定义分钟数校验，刷新或切换页面保留输入');
      await holdReply('scheduleSleep', async () => {
        await schedule.click();
        assert.ok(await schedule.isDisabled());
        await schedule.evaluate((b) => b.click());
      });
      await visible('[data-a=cancel-sleep]:enabled');
      await visible('#sleepIndicator');
      assert.deepEqual(last('scheduleSleep'), { op: 'scheduleSleep', mode: 'countdown', minutes: 46 });
      assert.equal(count('scheduleSleep'), 1);
      const first = { ...mock.settings };
      const firstTick = await el('#sleepClock').innerText();
      assert.match(firstTick, /^00:4[56]:\d\d$/);
      await page.waitForFunction((value) => document.querySelector('#sleepClock').innerText !== value, firstTick);
      await screenshot('mock-sleep-active.png');
      await click('sleep-mode', 'once');
      await el('#sleepDate').fill('2020-01-01');
      assert.ok(await schedule.isDisabled());
      const future = new Date(Date.now() + 2 * 86400000).toISOString().slice(0, 10);
      await el('#sleepDate').fill(future);
      await el('#sleepTime').fill('22:35');
      await text('[data-a=schedule-sleep]', /替换/);
      await schedule.click();
      await text('#sleepDetail', /22:35/);
      assert.deepEqual(last('scheduleSleep'), {
        op: 'scheduleSleep', mode: 'once', date: future, time: '22:35', replaceId: first.sleep.id,
      });
      await page.evaluate((prefs) => window.sleepTimerChanged(prefs), first);
      await text('#sleepDetail', /22:35/);
      passed('倒计时逐秒更新，拒绝重复提交、过去的时间和过期回执，指定时间可替换当前任务');
      const once = mock.settings.sleep;
      await click('sleep-mode', 'daily');
      await el('#sleepTime').fill('23:00');
      await hidden('#sleepDate');
      await schedule.click();
      await text('#sleepDetail', /每天/);
      assert.deepEqual(last('scheduleSleep'), {
        op: 'scheduleSleep', mode: 'daily', time: '23:00', replaceId: once.id,
      });
      const daily = mock.settings.sleep;
      await click('settings');
      await el('#language').selectOption('en');
      await visible('html[lang=en] #language:enabled');
      await click('sleep');
      await text('#sleepDetail', /Daily/);
      await text('h1', /Sleep timer/);
      await screenshot('mock-sleep-en.png');
      await page.setViewportSize({ width: 780, height: 525 });
      await page.emulateMedia({ colorScheme: 'dark' });
      for (const mode of ['daily', 'countdown', 'once']) {
        await click('sleep-mode', mode);
        await expectLayout();
        assert.doesNotMatch(await el('main').innerText(), /\p{Script=Han}/u);
      }
      await screenshot('mock-sleep-dark-en.png');
      mock.fail.cancelSleep = 'Cancel failed';
      await cancel.click();
      await visible('#toast.show:has-text("Cancel failed")');
      assert.equal(mock.settings.sleep.id, daily.id);
      delete mock.fail.cancelSleep;
      await cancel.click();
      await hidden('#sleepIndicator');
      assert.deepEqual(last('cancelSleep'), { op: 'cancelSleep', id: daily.id });
      assert.ok(await cancel.isHidden());
      passed('每天定时、最小窗口英文深色布局、取消失败重试和目标任务核对');
      await click('sleep-mode', 'countdown');
      await input.fill('83');
      // A native notification can arrive while the list and an older settings snapshot are in flight.
      await holdReply('list', async () => {
        await page.evaluate(() => { void window.rescan(); });
        mock.settings.sleep = daily;
        mock.settings.sleepRevision++;
        await page.evaluate((prefs) => window.sleepTimerChanged(prefs), mock.settings);
      });
      await visible('#sleepIndicator');
      await text('#sleepDetail', /Daily/);
      await equals('#sleepMinutes', 83);
      await cancel.click();
      await hidden('[data-a=cancel-sleep]');
      assert.equal(writesToScreens(), 0);
      assert.equal(count('awake'), 0);
      passed('菜单栏与主窗口实时同步，旧刷新不覆盖新任务，不写入屏幕或常亮设置');
      return;
    }
    await visible('#adj-brightness');
    assert.equal(count('ready'), 1);
    assert.equal(await button('device').count(), 2);
    await text('h1', /LU28R55/);
    await equals('#adj-brightness', 73);
    await equals('#adj-contrast', 75);
    await expectSwitch(true);
    await expectRoles(mock.samsung, mock.internal);
    if (languages) {
      const english = async (name) => {
        const errors = await page.evaluate(() => {
          const issues = [];
          const candidates = document.querySelectorAll(
            'main, aside, dialog[open], button, a, .setting, .nav, .tabs, .powerbar, .roles',
          );
          for (const node of candidates) {
            if (!node.offsetWidth) continue;
            if (node.scrollWidth > node.clientWidth + 1)
              issues.push(node.className + ' overflows ' + (node.scrollWidth - node.clientWidth) + 'px');
          }
          // The language picker intentionally includes language names in their own script.
          for (const e of document.querySelectorAll('aside,main,dialog[open]')) {
            const copy = e.cloneNode(true);
            copy.querySelectorAll('.setting:has(#language), #language').forEach((item) => item.remove());
            const labels = [
              copy.textContent,
              ...[...copy.querySelectorAll('*')].flatMap((n) =>
                ['aria-label', 'title', 'placeholder', 'aria-valuetext'].map(
                  (k) => n.getAttribute(k) || '',
                ),
              ),
            ].join(' ');
            const residual = labels.match(/[\p{Script=Han}]+/gu);
            if (residual) issues.push(...residual);
          }
          return issues;
        });
        assert.deepEqual(errors, [], name);
      };
      async function choose(value, expected) {
        await el('#language').selectOption(value);
        await page.waitForFunction(
          ([value, lang]) =>
            document.documentElement.lang === lang &&
            document.querySelector('#language')?.value === value &&
            !document.querySelector('#language').disabled,
          [value, expected],
        );
        assert.equal(last('language').value, value);
      }
      await click('settings');
      await equals('#language', 'system');
      await choose('en', 'en');
      await text('h1', /Settings/i);
      await english('Settings');
      await screenshot('mock-settings-en.png');
      await rescan();
      await equals('#language', 'en');
      assert.equal(mock.selected, mock.samsung.id);
      assert.doesNotMatch(last('secondaryMenu').title, /\p{Script=Han}/u);
      assert.equal(count('disconnect') + count('main') + count('hardware'), 0);
      passed('设置页切到英语并刷新，主副屏、快捷菜单和当前设备状态保持一致');
      for (const small of [false, true]) {
        await page.setViewportSize(small ? { width: 780, height: 525 } : { width: 890, height: 900 });
        await page.emulateMedia({ colorScheme: small ? 'dark' : 'light' });
        await click('device', 2);
        await visible('#adj-brightness');
        for (const t of ['light', 'modes', 'info', 'sound']) {
          await tab(t);
          await english(t);
          if (!small) await screenshot('mock-' + t + '-en.png');
        }
        await click('arrange');
        await mapPanel(mock.internal).click();
        await visible('#posX');
        await english('layout');
        if (!small) await screenshot('mock-arrange-en.png');
        await click('virtual');
        await visible('dialog');
        await english('virtual display');
        await page.keyboard.press('Escape');
        await hidden('dialog');
        await click('device', 1);
        await equals('#adj-brightness', 61);
        await english('internal display');
        await click('settings');
        await english('language picker');
      }
      passed('英文主面板、排列、虚拟屏弹窗及最小窗口暗色模式无残留中文或横向溢出');
      await page.setViewportSize({ width: 890, height: 790 });
      await page.emulateMedia({ colorScheme: 'light' });
      await click('device', 1);
      await visible('#adj-brightness');
      await secondary.click();
      await visible('#side [data-a=reconnect]');
      await visible('[data-a=secondary-toggle][aria-busy=false]');
      await english('restore display');
      await screenshot('mock-restore-en.png');
      await sideRestore.click();
      await hidden('#side [data-a=reconnect]');
      await visible('[data-a=secondary-toggle][aria-busy=false]');
      await click('device', 1);
      await click('settings');
      mock.systemLocale = 'en';
      await choose('zh-Hans', 'zh-Hans');
      await text('h1', /设置与快捷键/);
      await choose('system', 'en');
      await text('h1', /Settings/i);
      await choose('zh-Hans', 'zh-Hans');
      await text('h1', /设置与快捷键/);
      assert.equal(mock.selected, mock.internal.id);
      assert.equal(count('language'), 4);
      passed('英文、简体中文、跟随系统可来回切换，保持已选择的内建屏');
      return;
    }
    await screenshot('mock-light.png');
    await tab('modes');
    await page.setViewportSize({ width: 890, height: 900 });
    await screenshot('mock-modes.png');
    await click('arrange');
    await expectMode('extend');
    await mapPanel(mock.internal).click();
    await visible('#posX');
    await screenshot('mock-arrange.png');
    await page.setViewportSize({ width: 890, height: 650 });
    await click('device', 1);
    await equals('#adj-brightness', 61);
    await hidden('#adj-contrast');
    assert.equal(await button('tab', 'sound').count(), 0);
    await click('device', 2);
    await visible('#adj-contrast');
    passed('双屏识别、设备切换以及亮度、分辨率和屏幕排列预览');

    await equals('#desktopMode', 'extend');
    await changeMode('duplicate', true);
    await changeMode('extend', true);
    passed('主屏面板下拉框直接切换复制和扩展，核对镜像源及副屏标识');

    const ids = [mock.internal.uuid, mock.samsung.uuid].sort();
    assert.deepEqual(await options(primaryPicker), ids);
    assert.deepEqual(await options(secondaryPicker), ids);
    mock.fail.main = '模拟主屏切换被拒绝';
    await primaryPicker.selectOption(mock.internal.uuid);
    await visible('.role-error:has-text("模拟主屏切换被拒绝")');
    await expectRoles(mock.samsung, mock.internal);
    expectTarget('main', mock.internal);
    delete mock.fail.main;
    mock.ignore = 'main';
    await swap.click();
    await el('.role-error')
      .filter({ hasText: /未|没有|失败|仍|重试/ })
      .waitFor();
    await expectRoles(mock.samsung, mock.internal);
    assert.equal(count('main'), 2);
    assert.ok(mock.calls.findLastIndex((p) => p.op === 'list') > mock.calls.indexOf(last('main')));
    assert.doesNotMatch(await el('#toast').innerText(), /^已(将|设置|交换|互换|切换)/);
    delete mock.ignore;
    passed('主屏命令失败和系统未生效时回退选择并显示原因');

    // Both selectors and the switch must be locked while awaiting macOS.
    await changeRoles(
      () =>
        holdReply('main', async () => {
          await primaryPicker.selectOption(mock.internal.uuid);
          await expectRoleLock();
          await swap.evaluate((button) => button.click());
          await secondary.evaluate((button) => button.click());
          await page.evaluate(() => {
            void window.manageSecondary();
            void window.rescan();
          });
        }),
      mock.internal,
      mock.samsung,
    );
    await expectSwitch(true);
    assert.equal(writesToScreens(), 0);
    await changeRoles(
      () => secondaryPicker.selectOption(mock.internal.uuid),
      mock.samsung,
      mock.internal,
    );
    await expectSwitch(true);
    await changeRoles(() => swap.click(), mock.internal, mock.samsung);
    await changeRoles(() => swap.click(), mock.samsung, mock.internal);
    await expectSwitch(true);
    passed('两屏可用主屏、副屏下拉框或互换按钮直接切换，切换期间互斥并联动菜单');

    assert.equal(await awake.getAttribute('aria-pressed'), 'false');
    await awake.click();
    await visible('.head [data-a=awake][aria-pressed=true]');
    assert.equal(last('awake').value, true);
    await click('device', 1);
    await visible('.head [data-a=awake][aria-pressed=true]');
    mock.fail.awake = '模拟常亮失败';
    await awake.click();
    await visible('#toast.show:has-text("模拟常亮失败")');
    assert.equal(await awake.getAttribute('aria-pressed'), 'true');
    delete mock.fail.awake;
    await awake.click();
    await visible('.head [data-a=awake][aria-pressed=false]');
    assert.equal(last('awake').value, false);
    passed('常亮按钮开关、跨屏同步和请求失败后的状态保持');

    // The panel and the native menu must reject the same unsafe targets.
    for (const [screen, patch] of [
      [mock.internal, { offReason: '模拟设备不允许停用' }],
      [mock.internal, { mirror: 2 }],
      [mock.internal, { virtual: true }],
      [mock.samsung, { virtual: true }],
    ]) {
      const original = { ...screen };
      Object.assign(screen, patch);
      await rescan();
      await expectUnavailable();
      if (patch.offReason) await text('.power-note', /模拟设备不允许停用/);
      if (patch.mirror) await expectRoles(mock.samsung, null, false);
      Object.assign(screen, original);
      delete screen.offReason;
    }
    await rescan();
    await expectSwitch(true);
    assert.equal(writesToScreens(), 0);
    passed('副屏开关与菜单共同限制镜像、虚拟屏和不可停用的屏幕');

    mock.fail.disconnect = '模拟关闭被拒绝';
    await secondary.click();
    await visible('.power-note:has-text("模拟关闭被拒绝")');
    await expectSwitch(true);
    expectTarget('disconnect', mock.internal);
    assert.equal(mock.suspended.length, 0);
    assert.equal(await button('device').count(), 2);
    delete mock.fail.disconnect;

    // Exercise a positive acknowledgement with no effective change in either direction.
    const ignoredChange = async (op, on) => {
      const before = count(op);
      mock.ignore = op;
      await secondary.click();
      await visible(switchSelector + ':enabled');
      await expectSwitch(on);
      await text('.power-note', /未|没有|失败|仍|重试/);
      assert.equal(count(op), before + 1);
      expectTarget(op, mock.internal);
      assert.ok(mock.calls.findLastIndex((p) => p.op === 'list') > mock.calls.indexOf(last(op)));
      assert.doesNotMatch(await el('#toast').innerText(), /^已(关闭|恢复|开启|打开)/);
      delete mock.ignore;
    };
    await ignoredChange('disconnect', true);

    mock.ignore = 'disconnect';
    mock.fail.list = '模拟状态查询超时';
    await secondary.click();
    await visible('.power-note:has-text("模拟状态查询超时")');
    await expectSwitch(true);
    delete mock.ignore;
    delete mock.fail.list;
    await click('power-refresh');
    await hidden('.power-note');
    await expectSwitch(true);

    const beforeSwitch = writesToScreens();
    await holdReply('disconnect', async () => {
      await secondary.click();
      await visible(switchSelector + ':disabled');
      await expectRoleLock();
      assert.equal(await secondary.getAttribute('aria-busy'), 'true');
      await swap.evaluate((button) => button.click());
      await secondary.evaluate((button) => button.click());
      await page.evaluate(() => {
        void window.manageSecondary();
        void window.rescan();
      });
    });
    await expectSwitch(false);
    await expectRoles(mock.samsung, mock.internal, false);
    assert.equal(writesToScreens(), beforeSwitch + 1, 'duplicate operation during transition');
    await text('h1', /LU28R55/);
    assert.equal(await button('device').count(), 1);
    assert.ok(await sideRestore.isVisible());
    assert.deepEqual(mock.suspended, [mock.internal]);
    passed('关闭失败和未生效时保持原态，切换期间拒绝重复点击和菜单请求');

    mock.fail.reconnect = '模拟恢复失败';
    await secondary.click();
    await visible('.power-note:has-text("模拟恢复失败")');
    await expectSwitch(false);
    expectTarget('reconnect', mock.internal);
    assert.ok(await sideRestore.isEnabled());
    delete mock.fail.reconnect;
    await ignoredChange('reconnect', false);
    await sideRestore.click();
    await visible('#side [data-a=device][data-v="1"]');
    await expectSwitch(true);
    await expectRoles(mock.samsung, mock.internal);
    assert.equal(mock.suspended.length, 0);
    assert.equal(count('reconnect'), 3);
    await click('device', 2);
    await visible('#adj-contrast');
    passed('副屏恢复失败、未生效和侧栏一键恢复后的状态同步');

    await click('icc');
    await text('#dialog', /外屏示例/);
    await el('#icc').selectOption('0');
    await dismiss('cancel');
    assert.equal(count('profile'), 0);
    await click('icc');
    await el('#icc').selectOption('1');
    await dismiss('ok');
    assert.equal(last('profile').name, '测试<ICC>');
    await click('icc');
    await el('#icc').selectOption('-1');
    await dismiss('ok');
    assert.equal(last('profile').name, null);
    await tab('info');
    await click('edid');
    await visible('#toast:has-text("已导出")');
    assert.equal(last('edid').id, 2);
    await tab('light');
    passed('ICC 描述文件的选择、取消和恢复默认，EDID 导出入口');

    await click('sync');
    assert.equal(mock.sync, true);
    await el('#adj-brightness').press('ArrowLeft');
    assert.deepEqual(last('hardware'), {
      op: 'hardware',
      id: 2,
      uuid: 'mock-2',
      key: 'brightness',
      value: 72,
    });
    await text('output[for=adj-brightness]', /72%/);
    await el('#adj-contrast').press('ArrowRight');
    assert.equal(mock.values[2].contrast, 76);
    mock.fail.hardware = '硬件拒绝写入';
    await el('#adj-brightness').press('ArrowLeft');
    await visible('#toast:has-text("硬件拒绝写入")');
    await equals('#adj-brightness', 72);
    delete mock.fail.hardware;
    await page.evaluate(() => window.shortcut(0));
    await equals('#adj-brightness', 77);
    assert.deepEqual(last('step'), { op: 'step', key: 'brightness', delta: 5 });
    passed('亮度、对比度、同步、快捷键与写入失败后的数值回退');

    await click('apply', 2);
    await equals('#adj-kelvin', 3500);
    await equals('#adj-dim', 68);
    await el('#adj-kelvin').press('ArrowRight');
    await el('#adj-dim').press('ArrowLeft');
    await el('#rgb summary').click();
    await el('#adj-rgb2').press('ArrowLeft');
    const tone = { dim: 67, kelvin: 3550, rgb: [100, 100, 99] };
    assert.deepEqual(mock.samsung.tone, tone);
    await click('save');
    await el('#pname').fill('<b>睡前</b>');
    await dismiss('ok');
    assert.equal(await button('custom').innerText(), '<b>睡前</b>');
    assert.equal(await el('.userpreset b').count(), 0);
    await click('save');
    await el('#pname').fill('<b>睡前</b>');
    await el('#ok').click();
    await text('#problem', /同名/);
    await dismiss('cancel');
    assert.equal(count('preset'), 1);
    await click('reset');
    await equals('#adj-kelvin', 6500);
    await click('custom');
    assert.deepEqual(last('tone').tone, tone);
    await click('delete');
    await dismiss('ok');
    assert.deepEqual(mock.library.presets, {});
    passed('调光、色温、RGB、预设保存与重复检查、文本转义和删除');

    await tab('modes');
    assert.equal(await el('.mode-row').count(), 8);
    const highRes = el('.mode-row').filter({ hasText: '3840 × 2160' }).first();
    const tryHighRes = highRes.locator('[data-a=try]');
    mock.fail.mode = '显示模式失效';
    await tryHighRes.click();
    await visible('#toast:has-text("显示模式失效")');
    assert.ok(await tryHighRes.isEnabled());
    await hidden('dialog');
    delete mock.fail.mode;
    await tryHighRes.click();
    await visible('#time');
    assert.equal(last('mode').mode, 23);
    await dismiss('undo');
    await visible('.head .sub:has-text("1920 × 1080")');
    await click('filter', 'hi');
    assert.equal(await el('.mode-row').count(), 6);
    await el('#query').fill('6000');
    await text('.empty', /没有匹配/);
    await el('#query').fill('1920 × 1080');
    assert.equal(await el('.mode-row').count(), 1);
    assert.ok(await button('try').isDisabled());
    await el('.rate').selectOption('22');
    assert.ok(await button('try').isEnabled());
    await click('favorite');
    assert.equal(last('favorite').mode, 22);
    await click('filter', 'fav');
    await equals('.rate', 22);
    for (const action of ['undo', 'escape', 'timeout', 'keep']) {
      mock.expire = action === 'timeout';
      await click('try');
      await visible('#time');
      await text('#time', /15 秒/);
      assert.equal(mock.samsung.current.id, 22);
      if (action === 'escape') await page.keyboard.press('Escape');
      else if (!mock.expire) await el('#' + action).click();
      await hidden('dialog');
      const hz = action === 'keep' ? 30 : 60;
      await visible('.head .sub:has-text("' + hz + ' Hz")');
      assert.equal(mock.samsung.current.hz, hz);
    }
    assert.equal(count('revert'), 3);
    assert.equal(count('confirm'), 1);
    await click('favorite');
    await text('.empty', /收藏/);
    passed('HiDPI、搜索、刷新率、收藏、试用确认、还原、Esc 和超时');

    await tab('sound');
    await el('#adj-volume').press('ArrowRight');
    assert.equal(mock.values[2].volume, 37);
    await click('mute');
    assert.equal(mock.values[2].mute, 1);
    const writes = count('hardware');
    await el('#inputSource').selectOption('18');
    await text('#dialog h2', /HDMI 2/);
    await dismiss('cancel');
    assert.equal(count('hardware'), writes);
    await equals('#inputSource', 17);
    await el('#inputSource').selectOption('15');
    mock.fail.hardware = '输入源不支持';
    await el('#ok').click();
    await visible('#problem:has-text("输入源不支持")');
    assert.ok(await el('#ok').isEnabled());
    await equals('#inputSource', 17);
    delete mock.fail.hardware;
    await dismiss('ok');
    assert.equal(count('hardware'), writes + 2);
    assert.equal(mock.values[2].input, 15);
    await equals('#inputSource', 15);
    passed('音量、静音、输入源切换的确认和取消');

    await click('arrange');
    await expectRoles(mock.samsung, mock.internal);
    await changeRoles(() => swap.click(), mock.internal, mock.samsung);
    await changeRoles(() => primaryPicker.selectOption(mock.samsung.uuid), mock.samsung, mock.internal);
    passed('屏幕排列页共用主副屏选择和互换操作');

    await mapPanel(mock.internal).click();
    await equals('#layoutTarget', mock.internal.id);
    await mapPanel(mock.samsung).click();
    await equals('#layoutTarget', mock.samsung.id);
    assert.equal(count('arrange'), 0);
    const original = layoutSnapshot(mock.displays);
    await dragPanel(mock.internal, mock.samsung, 'up', 'escape');
    await dragPanel(mock.internal, mock.samsung, 'up', 'return');
    assert.deepEqual(layoutSnapshot(mock.displays), original);
    await hidden('[data-a=undo-drop]');
    passed('地图点击只选屏，拖动预览按 Esc 取消或返回原位不提交');

    mock.fail.arrange = '模拟移动被拒绝';
    await dragPanel(mock.internal, mock.samsung, 'up');
    await text('.layout-error', /模拟移动被拒绝/);
    delete mock.fail.arrange;
    mock.ignore = 'arrange';
    await dragPanel(mock.internal, mock.samsung, 'up');
    await text('.layout-error', /未|失败/);
    delete mock.ignore;
    assert.deepEqual(layoutSnapshot(mock.displays), original);
    await hidden('[data-a=undo-drop]');
    assert.ok((await mapBox(mock.internal)).x > (await mapBox(mock.samsung)).x);
    await click('refresh-layout');
    await hidden('.layout-error');
    passed('拖放失败与系统未生效时恢复实际位置并显示原因');

    for (const side of ['up', 'left', 'down', 'right']) {
      await dragPanel(mock.internal, mock.samsung, side);
      await visible('[data-a=undo-drop]');
    }
    const beforePrimaryDrag = layoutSnapshot(mock.displays);
    await dragPanel(mock.samsung, mock.internal, 'up');
    const drop = last('arrange');
    const previous = beforePrimaryDrag.find((s) => s.id === mock.internal.id);
    assert.deepEqual([mock.internal.x, mock.internal.y], [previous.x - drop.x, previous.y - drop.y]);
    await click('undo-drop');
    await hidden('[data-a=undo-drop]');
    expectTarget('arrange', mock.samsung);
    assert.deepEqual(layoutSnapshot(mock.displays), beforePrimaryDrag);
    passed('真实鼠标向四边拖动副屏自动贴边，拖动主屏保留原点，撤销还原');

    await el('#layoutTarget').selectOption('1');
    await click('move', 0);
    await dismiss('ok');
    assert.deepEqual([mock.internal.x, mock.internal.y], [-1728, -18]);
    await el('#posX').fill('1920');
    await el('#posY').fill('0');
    await click('position');
    await dismiss('ok');
    assert.deepEqual([mock.internal.x, mock.internal.y], [1920, 0]);
    await click('focus', 2);
    await equals('#layoutTarget', 2);
    mock.ignore = 'mirror';
    await click('duplicate');
    await visible('.layout-error');
    await expectMode('extend');
    delete mock.ignore;
    await changeMode('duplicate');
    await hidden('.layout-error');
    await hidden('.map.movable');
    assert.equal(await mapPanel(mock.internal).count(), 0);
    const combined = await mapBox(mock.samsung);
    const previousDrops = count('arrange');
    await page.mouse.move(combined.x, combined.y);
    await page.mouse.down();
    await page.mouse.move(combined.x + 75, combined.y - 10, { steps: 4 });
    await page.mouse.up();
    assert.equal(count('arrange'), previousDrops);
    await changeMode('extend');
    await visible('.map.movable');
    await el('#layoutTarget').selectOption('1');
    passed('排列页主屏选中时直接切换复制与扩展，镜像屏不可单独拖动');
    await click('main');
    await visible('dialog[open]');
    await dismiss('ok');
    assert.equal(mock.internal.main, true);
    await expectRoles(mock.internal, mock.samsung);
    await click('focus', 2);
    await equals('#layoutTarget', 2);
    passed('屏幕排列、地图选择、坐标、镜像与更换主屏');

    // The internal display now owns the desktop. Only the Samsung may be closed.
    await click('device', 1);
    await expectSwitch(true);
    await secondary.click();
    await expectSwitch(false);
    await expectRoles(mock.internal, mock.samsung, false);
    await visible('#adj-brightness');
    expectTarget('disconnect', mock.samsung);
    assert.equal(count('disconnect'), 5);
    assert.deepEqual(mock.displays, [mock.internal]);
    assert.deepEqual(mock.suspended, [mock.samsung]);
    await page.setViewportSize({ width: 890, height: 790 });
    await el('#toast.show').waitFor({ state: 'detached', timeout: 6000 });
    await screenshot('mock-restore.png');
    await secondary.click();
    await visible('#side [data-a=device][data-v="2"]');
    await expectSwitch(true);
    await expectRoles(mock.internal, mock.samsung);
    expectTarget('reconnect', mock.samsung);
    assert.equal(count('reconnect'), 4);
    assert.equal(mock.suspended.length, 0);
    await hidden('#side [data-a=reconnect]');
    await page.setViewportSize({ width: 890, height: 650 });
    passed('更换主屏后仅关闭副屏、恢复入口和主面板一键恢复');

    const extra = panel(4, '会议室屏', [mode(41, 1440, 900)], { x: 1728 });
    mock.displays.push(extra);
    mock.values[extra.id] = { brightness: 55, errors: {} };
    await rescan();
    const mainRequests = count('main');
    const otherIds = [mock.samsung.uuid, extra.uuid].sort();
    assert.deepEqual(await options(secondaryPicker), otherIds);
    await secondaryPicker.selectOption(extra.uuid);
    await rescan();
    await expectRoles(mock.internal, extra);
    await expectSwitch(true);
    assert.match(last('secondaryMenu').title, /会议室屏/);
    const previousCommand = last('secondaryMenu');
    await viaMenu();
    await expectSwitch(false);
    const beforeReplay = writesToScreens();
    await page.evaluate((stale) => window.manageSecondary(stale), previousCommand);
    assert.equal(writesToScreens(), beforeReplay, 'a stale menu must not reverse the power change');
    expectTarget('disconnect', extra);
    await expectRoles(mock.internal, extra, false);
    assert.deepEqual(await options(secondaryPicker), otherIds);
    await secondaryPicker.selectOption(mock.samsung.uuid);
    await expectRoles(mock.internal, mock.samsung);
    await expectSwitch(true);
    assert.match(last('secondaryMenu').title, /LU28R55/);
    await page.evaluate((stale) => window.manageSecondary(stale), previousCommand);
    assert.equal(writesToScreens(), beforeReplay, 'a stale menu must not toggle a different screen');
    await secondary.click();
    await expectSwitch(false);
    expectTarget('disconnect', mock.samsung);
    await equals('#secondary', mock.samsung.uuid);
    assert.equal(await sideRestore.count(), 2);
    await secondaryPicker.selectOption(extra.uuid);
    await viaMenu();
    await expectSwitch(true);
    expectTarget('reconnect', extra);
    await equals('#secondary', extra.uuid);
    assert.deepEqual(mock.suspended, [mock.samsung]);
    await sideRestore.click();
    await visible('#side [data-a=device][data-v="2"]');
    expectTarget('reconnect', mock.samsung);
    assert.equal(mock.suspended.length, 0);
    mock.displays.splice(mock.displays.indexOf(extra), 1);
    await rescan();
    await expectRoles(mock.internal, mock.samsung);
    assert.equal(count('main'), mainRequests, 'choosing a secondary changed the primary');
    await expectSwitch(true);
    passed('多个副屏用 UUID 选定目标，停用、恢复、刷新及菜单操作保持目标一致');

    await openFromMenu({ page: 'settings' });
    await text('h1', /设置与快捷键/);
    await visible('main [data-a=hotkeys]');
    await openFromMenu({ page: 'arrange' });
    await text('h1', /屏幕排列/);
    await visible('.map.movable');
    const virtualBefore = count('virtual');
    await openFromMenu({ page: 'virtual' });
    await visible('dialog[open] #vw');
    await text('#dialog h2', /新建虚拟屏/);
    await dismiss('cancel');
    assert.equal(count('virtual'), virtualBefore);
    passed('菜单栏打开设置、屏幕排列和新建虚拟屏弹窗，取消不创建');

    // Begin on a different display so a command sent to the current selection would fail.
    await click('device', mock.internal.id);
    await visible('#adj-brightness');
    expectTarget('select', mock.internal);
    const previousMode = mock.samsung.current;
    const menuMode = { page: 'modes', id: mock.samsung.id, uuid: mock.samsung.uuid, mode: 23 };
    const trialsBefore = count('mode');
    const restoresBefore = count('revert');
    const confirmsBefore = count('confirm');
    await openFromMenu(menuMode);
    await text('h1', /LU28R55/);
    await visible('.tabs .on[data-v=modes]');
    await visible('dialog[open] #time');
    assert.equal(count('mode'), trialsBefore + 1);
    expectTarget('mode', mock.samsung);
    assert.equal(last('mode').mode, menuMode.mode);
    assert.equal(mock.samsung.current.id, menuMode.mode);
    await dismiss('undo');
    await visible('.head .sub:has-text("' + previousMode.hz + ' Hz")');
    assert.equal(count('revert'), restoresBefore + 1);
    assert.equal(count('confirm'), confirmsBefore);
    assert.equal(mock.trial, null);
    assert.equal(mock.samsung.current, previousMode);
    passed('菜单栏从内建屏跳转到指定外屏的分辨率页，试用指定模式并立即还原');

    const rejectMenuMode = async (request, message) => {
      const start = mock.calls.length;
      await openFromMenu(request);
      await visible('#toast.show');
      await text('#toast', message);
      await hidden('dialog');
      const writes = mock.calls.slice(start).filter((c) => ['mode', 'confirm', 'revert'].includes(c.op));
      assert.deepEqual(writes, [], 'invalid menu request reached the display mode backend');
      assert.equal(mock.samsung.current, previousMode);
    };
    await rejectMenuMode({ ...menuMode, uuid: 'replaced-screen' }, /显示器已变更/);
    await rejectMenuMode({ ...menuMode, uuid: '' }, /显示模式已失效/);
    // The screen still exists but the mode advertised when the menu opened has disappeared.
    const originalModes = mock.samsung.modes;
    await visible('.mode-row:has(option[value="23"])');
    mock.samsung.modes = originalModes.filter((m) => m.id !== menuMode.mode);
    await rejectMenuMode(menuMode, /显示模式已失效/);
    await hidden('.mode-row:has(option[value="23"])');
    mock.samsung.modes = originalModes;
    await rescan();
    passed('菜单栏拒绝不匹配或空的 UUID 和刷新后失效的模式，未提交任何模式变更');

    await click('virtual');
    await text('#virtualSize', /3840 × 2160/);
    await el('#vw').fill('100');
    await el('#ok').click();
    await visible('#problem:has-text("尺寸无效")');
    await el('#vw').fill('1280');
    await el('#vh').fill('720');
    await el('#dpi').uncheck();
    await text('#virtualSize', /1280 × 720/);
    await dismiss('ok');
    await text('h1', /虚拟屏/);
    assert.deepEqual(last('virtual'), { op: 'virtual', w: 1280, h: 720, retina: false });
    await click('remove');
    await dismiss('ok');
    assert.equal(mock.displays.length, 2);
    await click('pip');
    assert.equal(count('pip'), 1);
    passed('虚拟屏尺寸提示、创建失败与重试、移除和画中画入口');

    await click('settings');
    await click('hotkeys');
    assert.equal(last('hotkeys').value, true);
    await el('main [data-a=awake]').click();
    assert.equal(last('awake').value, true);
    await page.setViewportSize({ width: 780, height: 525 });
    await page.emulateMedia({ colorScheme: 'dark' });
    await click('device', 2);
    delete mock.values[2].brightness;
    mock.values[2].errors.brightness = 'DDC/CI 无应答';
    await click('refresh');
    await visible('main:has-text("DDC/CI 无应答")');
    await hidden('#adj-brightness');
    await visible('#adj-dim');
    for (const t of ['light', 'modes', 'info', 'sound']) {
      await tab(t);
      assert.ok(await el('main').evaluate((e) => e.scrollWidth <= e.clientWidth), 'overflow in ' + t);
    }
    mock.displays.splice(mock.displays.indexOf(mock.samsung), 1);
    await page.evaluate(() => window.rescan());
    await text('h1', /内建显示器/);
    await equals('#adj-brightness', 61);
    await expectUnavailable();
    await expectRoles(mock.internal, null, false);
    assert.ok(!(await desktopMode.count()) || (await desktopMode.isDisabled()));
    await hidden('#side [data-a=reconnect]');
    await click('arrange');
    await expectRoles(mock.internal, null, false);
    assert.ok(await button('duplicate').isDisabled());
    assert.ok(await button('extend').isDisabled());
    await hidden('.map.movable');
    await text('main', /只有一台/);
    passed('设置、最小窗口暗色布局、硬件不可用、外屏断开与自动选屏');
  } finally {
    if (mock.issues.length) console.error('Bridge or page errors:', mock.issues);
    await context.close();
  }
}

(async () => {
  fs.mkdirSync(output, { recursive: true });
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  try {
    if (!process.env.LUMADESK_SLEEP_TEST_ONLY) {
      if (!process.env.LUMADESK_LANGUAGE_TEST_ONLY) await run(browser);
      await run(browser, true);
    }
    if (!process.env.LUMADESK_LANGUAGE_TEST_ONLY) await run(browser, false, true);
  } finally {
    await browser.close();
  }
})().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
