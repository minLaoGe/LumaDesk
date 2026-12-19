'use strict';
// Standalone offline test. Run with Node 20+, Playwright and Google Chrome.
// The simulated monitor IDs intentionally differ from the order in the list.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { setTimeout: delay } = require('node:timers/promises');
const { chromium } = require('playwright');
const root = path.resolve(__dirname, '..');
const output = path.join(root, 'target');
const menuWidth = 282;

function display(id, uuid, name, w, h, builtin = false) {
  const current = { id: 10 * id, w, h, pw: w * 2, ph: h * 2, hz: 60, hidpi: true };
  const modes = [
    { ...current, id: current.id - 1, w: 1440, h: 900, pw: 2880, ph: 1800 },
    current,
    { ...current, id: current.id + 1, w: 2048, h: 1152, pw: 4096, ph: 2304 },
  ];
  for (const m of modes) m.key = [m.w, m.h, m.pw, m.ph, m.hz].join('-');
  return {
    id, uuid, name, builtin, w, h, current, modes, main: false,
    virtual: false, mirror: null, x: 0, y: 0, offReason: null,
    tone: { dim: 100, kelvin: 6500, rgb: [100, 100, 100] },
  };
}

function mockDesk() {
  const internal = display(1, 'builtin-abc', 'Color LCD', 1728, 1117, true);
  const external = display(2, 'samsung-def', 'LU28R55', 1920, 1080);
  external.main = true;
  internal.x = external.w;
  const displays = [internal, external];
  const suspended = [];
  const restoreMain = new Set();
  const controls = {
    1: { brightness: 62, errors: {} },
    2: { brightness: 73, contrast: 75, volume: 34, mute: 2, input: 17, errors: {} },
  };
  const prefs = { awake: false, hotkeys: false, sleepRevision: 0, sleep: null };
  const trial = { remaining: null, notice: null };
  let sync = false;
  const calls = [];
  const issues = [];
  const fail = {};
  const noChange = new Set();
  const held = new Map();
  const targeted = new Set([
    'inspect', 'hardware', 'main', 'disconnect', 'disconnectMain', 'reconnect', 'arrange', 'mirror',
  ]);
  const native = new Set([
    'size', 'ready', 'settings', 'hotkeys', 'awake', 'navigate', 'quitMenu', 'closeMenu', 'pip',
    'scheduleSleep', 'cancelSleep',
  ]);
  function makeMain(d) {
    const { x, y } = d;
    for (const s of [...displays, ...suspended]) {
      s.main = d === s;
      s.x -= x;
      s.y -= y;
    }
  }
  function safeSecondary(d) {
    return d && !d.main && !d.virtual && !d.mirror && !d.offReason &&
      !displays.some((s) => s.mirror === d.id);
  }
  function request(p) {
    const { op, id, value } = p;
    calls.push(p);
    const d = (op === 'reconnect' ? suspended : displays).find((s) => s.id === id);
    if (targeted.has(op) || (op === 'navigate' && id != null)) {
      assert.ok(d, op + ' targeted a missing screen');
      assert.equal(p.uuid, d.uuid, 'stale or incorrect UUID for ' + op);
    }
    if (op === 'disconnect') {
      assert.ok(safeSecondary(d), 'unsafe disconnect');
      assert.ok(displays.some((s) => s.main && !s.virtual));
    }
    if (op === 'disconnectMain') {
      assert.equal(trial.remaining, null, 'cannot disable a display during a mode trial');
      assert.ok(d.main && !d.virtual && !d.mirror && !displays.some((s) => s.mirror === id));
      const replacement = displays.find((s) => s.id === p.replacementId);
      assert.ok(safeSecondary(replacement), 'unsafe or missing replacement');
      assert.equal(p.replacementUuid, replacement.uuid, 'stale replacement UUID');
    }
    if (op === 'main') assert.ok(!d.main && !d.mirror, 'invalid new main screen');
    if (fail[op]) return { ok: false, error: fail[op] };
    if (noChange.has(op)) return null;
    switch (op) {
      case 'list':
        return {
          // offReason limits the ordinary secondary switch. A safe main handoff is distinct.
          displays: displays.map((s) => s.main
            ? { ...s, offReason: prefs.locale === 'en' ? 'Main display' : '主屏不能直接关闭' }
            : s),
          suspended: suspended.map(({ id, uuid, name, builtin }) => ({ id, uuid, name, builtin })),
          sync, trial,
          library: { presets: {}, favorites: {} }, warning: null,
        };
      case 'settings': return { ...prefs };
      case 'scheduleSleep': {
        assert.equal(prefs.sleep, null, 'quick preset overwrote an existing timer');
        assert.equal(p.mode, 'countdown');
        assert.ok([15, 30, 60, 120].includes(p.minutes));
        const due = new Date(Date.now() + p.minutes * 60000);
        prefs.sleep = {
          id: 'mock-' + ++prefs.sleepRevision, mode: p.mode, minutes: p.minutes, at: due.getTime(),
          date: due.toLocaleDateString('sv-SE'), time: due.toTimeString().slice(0, 5),
        };
        return { ...prefs };
      }
      case 'cancelSleep':
        assert.ok(prefs.sleep && prefs.sleep.id === p.id, 'cancelled an obsolete timer');
        prefs.sleep = null;
        ++prefs.sleepRevision;
        return { ...prefs };
      case 'sync':
        assert.equal(typeof value, 'boolean');
        sync = value;
        return sync;
      case 'ready':
      case 'pip':
      case 'closeMenu':
      case 'quitMenu': return null;
      case 'size':
        assert.ok(Number.isFinite(p.height) && p.height > 0, 'invalid popover height');
        return null;
      case 'awake':
      case 'hotkeys':
        assert.equal(typeof value, 'boolean');
        prefs[op] = value;
        return prefs;
      case 'navigate':
        assert.ok(['light', 'modes', 'sound', 'info', 'arrange', 'settings', 'virtual', 'sleep'].includes(p.page));
        return null;
      case 'inspect': return controls[id];
      case 'hardware':
        assert.ok(Object.hasOwn(controls[id], p.key), 'unsupported hardware request');
        assert.ok(Number.isInteger(value) && value >= 0 && value <= 100);
        controls[id][p.key] = value;
        return { value, id, name: d.name, errors: [] };
      case 'main':
        makeMain(d);
        return null;
      case 'arrange': {
        assert.ok(!d.mirror && Number.isInteger(p.x) && Number.isInteger(p.y));
        const before = displays.map(({ id, uuid, x, y, w, h, main, mirror }) => ({
          id, uuid, x, y, w, h, main, mirror,
        }));
        const byId = (a, b) => a.id - b.id;
        assert.deepEqual([...p.screens].sort(byId), before.sort(byId), 'stale layout snapshot');
        if (d.main) {
          for (const panel of displays) {
            if (panel.main || panel.mirror) continue;
            panel.x -= p.x;
            panel.y -= p.y;
          }
        } else {
          d.x = p.x;
          d.y = p.y;
        }
        return null;
      }
      case 'mirror': {
        const source = displays.find((s) => s.main);
        assert.ok(!d.main);
        assert.equal(p.source, d.mirror ? null : source.id);
        assert.equal(p.sourceUuid, d.mirror ? null : source.uuid);
        d.mirror = p.source;
        return null;
      }
      case 'disconnect':
        suspended.push(...displays.splice(displays.indexOf(d), 1));
        return null;
      case 'disconnectMain':
        makeMain(displays.find((s) => s.id === p.replacementId));
        restoreMain.add(d.uuid);
        suspended.push(...displays.splice(displays.indexOf(d), 1));
        return null;
      case 'reconnect':
        displays.push(...suspended.splice(suspended.indexOf(d), 1));
        if (restoreMain.delete(d.uuid)) makeMain(d);
        return null;
      default: throw Error('Unsupported menu operation ' + op);
    }
  }
  function hold(op) {
    let release;
    held.set(op, new Promise((resolve) => { release = resolve; }));
    return () => {
      held.delete(op);
      release();
    };
  }
  async function dispatch(p) {
    try {
      const data = request(p);
      if (held.has(p.op)) await held.get(p.op);
      const result = data?.ok === false ? data : { ok: true, data };
      return native.has(p.op) ? result : JSON.stringify(result);
    } catch (e) {
      issues.push(e.message);
      return { ok: false, error: e.message };
    }
  }
  return {
    dispatch, hold, calls, issues, internal, external, controls, prefs, displays, suspended, trial, fail, noChange,
  };
}

async function run(browser) {
  const desk = mockDesk();
  const { external, internal, controls, calls, issues } = desk;
  const context = await browser.newContext({
    offline: true, acceptDownloads: false, colorScheme: 'light', locale: 'zh-CN',
    deviceScaleFactor: 2, viewport: { width: menuWidth, height: 760 }, reducedMotion: 'reduce',
  });
  const page = await context.newPage();
  page.setDefaultTimeout(3500);
  page.on('pageerror', (e) => issues.push(e.message));
  page.on('request', (req) => issues.push('Unexpected request ' + req.url()));
  await page.exposeFunction('mockDesk', desk.dispatch);
  await page.evaluate(() => {
    window.webkit = { messageHandlers: { desk: { postMessage: window.mockDesk } } };
  });

  const card = (d) => page.locator('[data-screen="' + d.id + '"]');
  const action = (name, d) => (d ? card(d) : page).locator('[data-a="' + name + '"]');
  const slider = (d, key) => card(d).locator('input[data-key="' + key + '"]');
  const status = (s) => page.locator('#status').filter({ hasText: s }).waitFor();
  const checked = async (name, value) => {
    await page.locator('[data-a="' + name + '"][aria-checked="' + value + '"]').waitFor();
  };
  const last = (op) => calls.findLast((p) => p.op === op);
  const count = (op) => calls.filter((p) => p.op === op).length;
  const passed = (label) => {
    assert.deepEqual(issues, []);
    console.log('✓', label);
  };
  const eventually = async (predicate, message) => {
    const until = Date.now() + 3500;
    while (!(await predicate())) {
      assert.deepEqual(issues, []);
      assert.ok(Date.now() < until, message);
      await delay(25);
    }
  };
  const sent = async (op, act, d) => {
    const before = count(op);
    await act();
    await eventually(() => count(op) > before, 'missing ' + op);
    assert.equal(count(op), before + 1, 'duplicate ' + op);
    const p = last(op);
    if (d) assert.deepEqual([p.id, p.uuid], [d.id, d.uuid], op);
    return p;
  };
  const reload = () => page.evaluate(() => window.reloadMenu());
  const firstScreen = async (d) => {
    assert.equal(await page.locator('[data-screen]').first().getAttribute('data-screen'), String(d.id));
  };
  const expanded = async (d) => {
    await card(d).locator('[data-a=expand][aria-expanded=true]').waitFor();
    await slider(d, 'brightness').waitFor();
    await slider(d, 'resolution').waitFor();
  };
  const open = async (d) => {
    if ((await action('expand', d).getAttribute('aria-expanded')) !== 'true') {
      await action('expand', d).click();
    }
    await expanded(d);
  };
  const collapse = async (d) => {
    await action('expand', d).click();
    await card(d).locator('[data-a=expand][aria-expanded=false]').waitFor();
    await slider(d, 'brightness').waitFor({ state: 'hidden' });
  };
  const moreControls = async (d) => {
    await open(d);
    if (!(await action('modes', d).isVisible())) await action('more-controls', d).click();
    await action('modes', d).waitFor();
    await action('details', d).waitFor();
  };
  const moreTools = async (name) => {
    if (!(await action(name).isVisible())) await action('more').click();
    await action(name).waitFor();
  };
  const confirmArea = page.locator('#power-confirm');
  const powerCalls = () => calls.filter((p) =>
    ['main', 'disconnect', 'disconnectMain', 'reconnect'].includes(p.op));
  const checkMain = async (d, canSwitch) => {
    assert.ok(d.main);
    await firstScreen(d);
    await card(d).locator('strong').waitFor();
    assert.equal(await action('power', d).isEnabled(), canSwitch);
    assert.equal(await action('power', d).getAttribute('aria-checked'), 'true');
    assert.ok(!(await action('main', d).isVisible()));
  };
  const blockedMain = async (d) => {
    await checkMain(d, false);
    const button = action('power', d);
    const before = powerCalls().length;
    assert.equal(await button.getAttribute('aria-disabled'), 'true');
    // Use a real pointer here. Playwright's normal click refuses aria-disabled targets.
    const reason = await button.getAttribute('title');
    assert.ok(reason?.trim());
    await button.click({ force: true });
    await status(reason);
    assert.equal(await confirmArea.isVisible(), false);
    assert.equal(powerCalls().length, before);
  };
  const beginMainOff = async (d, replacement) => {
    const before = powerCalls().length;
    await checkMain(d, true);
    await action('power', d).click();
    await confirmArea.waitFor();
    assert.equal(await action('power', d).getAttribute('aria-expanded'), 'true');
    const message = await confirmArea.textContent();
    for (const screen of [d, replacement]) {
      const label = await action('expand', screen).getAttribute('title');
      assert.ok(label && message.includes(label), 'confirmation is missing ' + label);
    }
    await action('confirm-off').waitFor();
    await action('cancel-off').waitFor();
    await checkWidth();
    assert.equal(powerCalls().length, before, 'opening confirmation must leave both displays active');
  };
  const cancelMainOff = async (escape = false) => {
    const before = powerCalls().length;
    const closed = count('closeMenu');
    if (escape) await page.keyboard.press('Escape');
    else await action('cancel-off').click();
    await confirmArea.waitFor({ state: 'hidden' });
    assert.equal(count('closeMenu'), closed, 'Esc should dismiss confirmation only');
    assert.equal(await action('power', desk.displays.find((s) => s.main)).getAttribute('aria-expanded'), 'false');
    assert.equal(powerCalls().length, before);
  };
  const mainRoundTrip = async (d, replacement) => {
    const before = powerCalls().length;
    const layout = () => desk.displays.map((s) => [s.uuid, s.main, s.x, s.y]).sort();
    const original = layout();
    const release = desk.hold('disconnectMain');
    try {
      const p = await sent('disconnectMain', () => action('confirm-off').click(), d);
      assert.deepEqual([p.replacementId, p.replacementUuid], [replacement.id, replacement.uuid]);
      assert.ok(await action('power', d).isDisabled());
      assert.ok(await action('power', replacement).isDisabled());
      await action('power', d).evaluate((b) => b.click());
      assert.equal(powerCalls().length, before + 1, 'duplicate operation while disconnecting');
    } finally {
      release();
    }
    await confirmArea.waitFor({ state: 'hidden' });
    await card(d).waitFor({ state: 'hidden' });
    await eventually(() => action('reconnect').isEnabled(), 'former main display cannot reconnect');
    await firstScreen(replacement);
    await card(replacement).locator('strong').waitFor();
    assert.equal(await action('reconnect').getAttribute('aria-checked'), 'false');
    assert.equal(desk.suspended[0].uuid, d.uuid);
    assert.ok(replacement.main);
    await sent('reconnect', () => action('reconnect').click(), d);
    await eventually(() => action('power', d).isEnabled(), 'restored main switch is unavailable');
    await checkMain(d, true);
    assert.deepEqual(layout(), original);
    assert.deepEqual(powerCalls().slice(before).map((p) => p.op), ['disconnectMain', 'reconnect']);
  };
  const checkWidth = async () => {
    const overflow = await page.evaluate(() => {
      const els = document.querySelectorAll('[data-screen], button, input, select, .spec, output');
      return [...els].filter((el) => {
        const r = el.getBoundingClientRect();
        const clipped = el.matches('.row, .spec') &&
          (el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1);
        return r.width > 0 && (r.left < -1 || r.right > innerWidth + 1 || clipped);
      }).map((el) => el.outerHTML.slice(0, 100));
    });
    assert.deepEqual(overflow, [], 'controls outside menu width');
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  };
  const screenshot = async (scheme, name = 'test-' + scheme) => {
    await page.emulateMedia({ colorScheme: scheme });
    await page.mouse.move(0, 0);
    await page.evaluate(() => document.fonts.ready);
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    // The resize message may still be in flight after the last animation frame.
    const height = Math.ceil((await page.locator('#popup').boundingBox()).height);
    await eventually(() => last('size')?.height === height, 'native size did not match the rendered menu');
    assert.ok(height < 1600);
    assert.equal(height, Math.ceil(last('size').height));
    await page.setViewportSize({ width: menuWidth, height });
    await checkWidth();
    await page.screenshot({ path: path.join(output, 'menu-' + name + '.png'), animations: 'disabled' });
    return height;
  };
  const adjust = async (d, key, fail = false) => {
    const input = slider(d, key);
    const old = controls[d.id][key];
    assert.equal(Number(await input.inputValue()), old);
    if (fail) desk.fail.hardware = '模拟写入失败';
    const p = await sent('hardware', () => input.press('ArrowRight'), d);
    assert.equal(p.key, key);
    assert.ok(p.value > old);
    const expected = fail ? old : p.value;
    if (fail) await status(desk.fail.hardware);
    await eventually(async () => Number(await input.inputValue()) === expected, 'slider value ' + key);
    assert.equal(controls[d.id][key], expected);
    delete desk.fail.hardware;
  };

  try {
    const html = fs.readFileSync(path.join(root, 'ui/menu.html'), 'utf8')
      .replace('/*LAYOUT*/', () => fs.readFileSync(path.join(root, 'ui/layout.js'), 'utf8'))
      .replace('<body>', '<body class="sample">');
    await page.setContent(html);
    await eventually(() => count('ready') > 0, 'missing ready');
    await firstScreen(external);
    await expanded(external);
    assert.equal(await action('expand', internal).getAttribute('aria-expanded'), 'false');
    assert.ok(!(await slider(internal, 'brightness').isVisible()));
    assert.ok(!(await slider(external, 'contrast').isVisible()));
    for (const name of ['map', 'awake', 'sleep', 'refresh', 'settings', 'quit']) {
      await action(name).waitFor();
    }
    await checkMain(external, true);
    assert.equal(count('hardware') + powerCalls().length, 0);
    await screenshot('light');

    const presets = action('sleep-preset');
    const preset = (m) => page.locator('[data-a=sleep-preset][data-minutes="' + m + '"]');
    const clock = page.locator('#sleep-remaining');
    const sleepDetail = page.locator('.sleep-detail');
    const notifySleep = (settings) => page.evaluate((s) => window.sleepTimerChanged(s), settings);
    await action('sleep').click();
    assert.deepEqual(await presets.allTextContents(), ['15 分钟', '30 分钟', '1 小时', '2 小时']);
    assert.match(await sleepDetail.innerText(), /Mac 睡眠/);
    await screenshot('light', 'sleep');
    const goSleep = await sent('navigate', () => action('sleep-settings').click());
    assert.deepEqual(goSleep, { op: 'navigate', page: 'sleep' });
    assert.equal(count('scheduleSleep'), 0, 'navigation started a countdown');
    for (const minutes of [15, 30, 60, 120]) {
      const release = desk.hold('scheduleSleep');
      try {
        const payload = await sent('scheduleSleep', () => preset(minutes).click());
        assert.deepEqual(payload, { op: 'scheduleSleep', mode: 'countdown', minutes });
        assert.ok(await preset(15).isDisabled());
        assert.ok(await action('sleep-settings').isDisabled());
      } finally {
        release();
      }
      await clock.waitFor();
      assert.equal(await presets.count(), 0);
      assert.ok((await sleepDetail.innerText()).includes(desk.prefs.sleep.time));
      if (minutes === 30) {
        await screenshot('light', 'sleep-active');
        await action('sleep').click();
        await sleepDetail.waitFor({ state: 'hidden' });
        const height = Math.ceil((await page.locator('#popup').boundingBox()).height);
        await eventually(() => last('size')?.height === height, 'drawer resize still in flight');
        const now = await clock.innerText();
        assert.match(now, /^00:(30:00|29:\d\d)$/);
        const before = calls.length;
        const button = await action('sleep').elementHandle();
        await eventually(async () => (await clock.innerText()) !== now, 'sleep clock did not tick');
        assert.equal(calls.length, before, 'clock ticks should not poll the bridge');
        assert.ok(await button.evaluate((b) => b.isConnected), 'clock rebuilt the tools');
        await action('sleep').click();
        await reload();
        await clock.waitFor();
      }
      const { id } = desk.prefs.sleep;
      const cancel = await sent('cancelSleep', () => action('sleep-cancel').click());
      assert.deepEqual(cancel, { op: 'cancelSleep', id });
      await preset(15).waitFor();
      assert.equal(await clock.count(), 0);
      if (minutes === 15) {
        // The second click on Cancel now lands on a preset in the same spot.
        await preset(60).dispatchEvent('click', { detail: 2 });
        assert.ok(await preset(15).isEnabled());
        assert.equal(count('scheduleSleep'), 1);
      }
    }
    assert.equal(count('awake') + count('hardware') + powerCalls().length, 0);
    passed('睡眠定时四个倒计时预设、逐秒更新、取消与自定义页面跳转，独立于常亮和屏幕开关');

    const pending = desk.hold('list');
    const snapshots = count('settings');
    const reloading = reload();
    try {
      await eventually(() => count('settings') > snapshots, 'expected settings snapshot');
      ++desk.prefs.sleepRevision;
      desk.prefs.sleep = { id: 'daily', mode: 'daily', time: '23:30', at: Date.now() + 500000 };
      await notifySleep(desk.prefs);
    } finally {
      pending();
    }
    await reloading;
    assert.match(await sleepDetail.innerText(), /每天 23:30/);
    const oldSettings = { ...desk.prefs };
    const oldCancel = desk.hold('cancelSleep');
    try {
      await sent('cancelSleep', () => action('sleep-cancel').click());
      assert.ok(await action('sleep-cancel').isDisabled());
      ++desk.prefs.sleepRevision;
      desk.prefs.sleep = {
        id: 'once', mode: 'once', date: '2030-01-01', time: '21:45', at: Date.now() + 172800000,
      };
      await notifySleep(desk.prefs);
    } finally {
      oldCancel();
    }
    await eventually(() => action('sleep-cancel').isEnabled(), 'cancel lock stuck');
    await notifySleep(oldSettings);
    assert.match(await sleepDetail.innerText(), /2030-01-01 21:45/);
    assert.equal(await presets.count(), 0);
    await checkWidth();
    desk.fail.cancelSleep = '模拟取消失败';
    await sent('cancelSleep', () => action('sleep-cancel').click());
    await status(desk.fail.cancelSleep);
    assert.ok(await action('sleep-cancel').isEnabled());
    assert.equal(await presets.count(), 0);
    delete desk.fail.cancelSleep;
    await sent('cancelSleep', () => action('sleep-cancel').click());
    await preset(30).waitFor();
    desk.fail.scheduleSleep = '模拟计划失败';
    await sent('scheduleSleep', () => preset(30).click());
    await status(desk.fail.scheduleSleep);
    assert.ok(await preset(30).isEnabled());
    assert.equal(await clock.count(), 0);
    delete desk.fail.scheduleSleep;
    Object.assign(desk.prefs, { locale: 'en' });
    await reload();
    assert.equal(await action('sleep').innerText(), 'Sleep timer');
    assert.match(await sleepDetail.innerText(), /Put Mac to sleep/);
    await screenshot('dark', 'sleep-en');
    await sent('scheduleSleep', () => preset(60).click());
    await action('sleep-cancel').waitFor();
    assert.equal(await action('sleep-cancel').innerText(), 'Cancel timer');
    assert.doesNotMatch(await page.locator('#sleep-control').innerHTML(), /\p{Script=Han}/u);
    await screenshot('dark', 'sleep-active-en');
    await sent('cancelSleep', () => action('sleep-cancel').click());
    await preset(15).waitFor();
    await action('sleep').click();
    delete desk.prefs.locale;
    await reload();
    passed('睡眠状态推送、陈旧回执防护、跨窗口替换、失败回退与双语明暗布局');

    await action('map').click();
    await page.locator('#diagram').waitFor();
    const mapHeight = await screenshot('light', 'test-map');
    await action('map').click();
    await open(internal);
    await expanded(external);
    await collapse(external);
    await expanded(internal);
    await open(external);
    await collapse(internal);
    await expanded(external);
    await moreControls(external);
    await slider(external, 'volume').waitFor();
    await slider(external, 'contrast').waitFor();
    const darkHeight = await screenshot('dark');
    passed('主屏置顶和电源保护、各卡片独立展开与收起、明暗菜单宽度');

    // Reload the existing popover so that open cards and drawers survive a language change.
    const locale = () => page.locator('html').getAttribute('lang');
    const title = (d) => action('expand', d).getAttribute('title');
    const noChinese = async () => {
      assert.doesNotMatch(await page.locator('#popup').innerHTML(), /\p{Script=Han}/u);
    };
    assert.equal(await locale(), 'zh-Hans', 'legacy settings should default to Chinese');
    assert.equal(await title(internal), '内建显示器');
    Object.assign(desk.prefs, { language: 'system', locale: 'en' });
    await reload();
    assert.equal(await locale(), 'en');
    assert.equal(await title(external), external.name);
    assert.equal(await title(internal), 'Built-in Display');
    assert.equal(await card(external).locator('strong').getAttribute('aria-label'), 'Main Display');
    assert.equal(await action('tools').innerText(), 'Tools');
    assert.equal(await action('awake').innerText(), 'Keep Displays Awake');
    assert.equal(await action('more').getAttribute('aria-label'), 'More Options');
    assert.match(await action('power', external).getAttribute('title'), /main display/i);
    assert.equal(await action('power', internal).getAttribute('aria-label'), 'Turn off Built-in Display');
    for (const key of ['brightness', 'contrast', 'volume', 'resolution']) {
      const label = key[0].toUpperCase() + key.slice(1);
      assert.equal(await slider(external, key).getAttribute('aria-label'), external.name + ' · ' + label);
    }
    const modeSlider = slider(external, 'resolution');
    assert.equal(await modeSlider.getAttribute('aria-valuetext'), '1920×1080 · HiDPI');
    assert.match(await modeSlider.locator('..').locator('..').getAttribute('title'), /15 seconds/);
    await noChinese();
    assert.equal(await screenshot('dark', 'en-dark'), darkHeight);
    await action('more-controls', external).click();
    await action('map').click();
    const map = page.locator('#diagram');
    assert.equal(await map.getAttribute('aria-label'), 'Drag to arrange displays');
    for (const [d, name] of [[internal, 'Built-in Display'], [external, external.name]]) {
      const tile = map.locator('[data-tile="' + d.id + '"]');
      assert.equal(await tile.innerText(), name);
      assert.equal(await tile.getAttribute('title'), name);
    }
    await noChinese();
    assert.equal(await screenshot('light', 'en-map'), mapHeight);
    await beginMainOff(external, internal);
    await noChinese();
    await cancelMainOff(true);
    await action('mirror').click();
    await moreTools('hotkeys');
    assert.equal(await action('extend').innerText(), 'Extend');
    assert.equal(await action('duplicate').innerText(), 'Mirror');
    assert.equal(await action('reconnect-all').innerText(), 'Reconnect All Displays');
    await checkWidth();
    await noChinese();
    const originalName = external.name;
    external.name = '办公屏 & ' + originalName;
    desk.trial.remaining = 8000;
    await reload();
    await status('Confirm or revert');
    assert.equal(await title(external), external.name, 'device names must stay untranslated');
    desk.trial.remaining = null;
    Object.assign(desk.prefs, { language: 'zh-Hans', locale: 'zh-Hans' });
    await reload();
    assert.equal(await locale(), 'zh-Hans');
    assert.equal(await title(external), external.name);
    assert.equal(await title(internal), '内建显示器');
    assert.equal(await action('tools').innerText(), '工具');
    assert.equal(await action('duplicate').innerText(), '复制（镜像）');
    assert.equal(await action('more').getAttribute('aria-label'), '更多选项');
    assert.equal(await page.locator('#status').innerText(), '', 'old status after language change');
    external.name = originalName;
    await reload();
    await action('more').click();
    await action('mirror').click();
    await moreControls(external);
    passed('中英切换与恢复、菜单标题、设备原名、图块、辅助文字、明暗布局与尺寸');

    await beginMainOff(external, internal);
    await cancelMainOff();
    await beginMainOff(external, internal);
    await reload();
    assert.ok(!(await confirmArea.isVisible()), 'reload kept an unconfirmed request');
    await beginMainOff(external, internal);
    desk.displays.splice(desk.displays.indexOf(internal), 1);
    await reload();
    assert.ok(!(await confirmArea.isVisible()), 'removed replacement still selectable');
    await blockedMain(external);
    const virtualScreen = display(internal.id, 'virtual-123', 'Virtual test screen', 1280, 720);
    virtualScreen.virtual = true;
    desk.displays.push(virtualScreen);
    await reload();
    await blockedMain(external);
    desk.displays.pop();
    desk.displays.push(internal);
    await reload();
    assert.equal(powerCalls().length, 0);
    await beginMainOff(external, internal);
    desk.fail.disconnectMain = '模拟主屏关闭失败';
    await sent('disconnectMain', () => action('confirm-off').click(), external);
    await status(desk.fail.disconnectMain);
    delete desk.fail.disconnectMain;
    await eventually(() => action('power', external).isEnabled(), 'main switch unavailable after failure');
    assert.equal(desk.displays.length, 2);
    assert.equal(desk.suspended.length, 0);
    assert.deepEqual(powerCalls().map((p) => p.op), ['disconnectMain']);
    if (!(await confirmArea.isVisible())) await beginMainOff(external, internal);
    desk.noChange.add('disconnectMain');
    await sent('disconnectMain', () => action('confirm-off').click(), external);
    await status('系统未确认');
    desk.noChange.delete('disconnectMain');
    await eventually(() => action('power', external).isEnabled(), 'main switch unavailable after a no-op');
    await beginMainOff(external, internal);
    await mainRoundTrip(external, internal);
    passed('外接主屏关开、取消与 Esc、虚拟屏和拔插保护、失败与假成功重试、操作互斥');

    const extra = display(3, 'portable-ghi', 'Portable 15', 1600, 900);
    extra.x = -extra.w;
    controls[extra.id] = { brightness: 47, errors: {} };
    desk.displays.push(extra);
    await reload();
    await beginMainOff(external, extra);
    const candidates = page.locator('select#replacement');
    const choices = await candidates.locator('option').allTextContents();
    assert.equal(choices.length, 2);
    assert.ok(choices.every((s) => !s.includes(external.name)));
    assert.deepEqual((await candidates.locator('option').evaluateAll((opts) =>
      opts.map((o) => o.value))).sort(), [internal.uuid, extra.uuid].sort());
    const selected = choices.findIndex((s) => s.includes(extra.name));
    assert.ok(selected >= 0);
    await candidates.selectOption({ index: selected });
    await mainRoundTrip(external, extra);
    desk.displays.splice(desk.displays.indexOf(extra), 1);
    await reload();
    await moreControls(external);
    passed('多屏选择指定替代主屏并恢复原主副屏');

    await adjust(external, 'contrast');
    await adjust(external, 'volume');
    await adjust(external, 'brightness', true);
    await adjust(external, 'brightness');
    const externalLevel = controls[external.id].brightness;
    await open(internal);
    await expanded(external);
    assert.ok(!(await slider(internal, 'contrast').isVisible()));
    await adjust(internal, 'brightness');
    assert.equal(controls[external.id].brightness, externalLevel);
    passed('内外屏亮度和外屏音量与对比度定向写入，失败回退');

    await sent('awake', () => action('awake').click());
    assert.equal(desk.prefs.awake, true);
    await checked('awake', true);
    desk.fail.awake = '模拟常亮请求失败';
    await sent('awake', () => action('awake').click());
    await status(desk.fail.awake);
    await checked('awake', true);
    assert.ok(await action('awake').isEnabled());
    delete desk.fail.awake;
    await moreTools('hotkeys');
    await sent('hotkeys', () => action('hotkeys').click());
    assert.equal(desk.prefs.hotkeys, true);
    await checked('hotkeys', true);
    await sent('sync', () => action('sync').click());
    await checked('sync', true);
    assert.ok(await action('reconnect-all').isDisabled());
    await checkWidth();
    await sent('list', () => action('refresh').click());
    await checked('sync', true);
    passed('常亮失败回退、全局快捷键、多屏同步和刷新');

    await open(external);
    const range = slider(external, 'resolution');
    const prior = await range.inputValue();
    await range.scrollIntoViewIfNeeded();
    const box = await range.boundingBox();
    const resolution = await sent('navigate', async () => {
      const before = count('navigate');
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.mouse.down();
      try {
        await page.mouse.move(box.x + box.width - 2, box.y + box.height / 2, { steps: 7 });
        assert.equal(count('navigate'), before, 'started mode preview during drag');
      } finally {
        await page.mouse.up();
      }
    }, external);
    assert.equal(resolution.page, 'modes');
    assert.equal(resolution.mode, external.modes.at(-1).id);
    assert.equal(await range.inputValue(), prior);
    assert.equal(count('mode'), 0, 'menu must delegate mode preview to the main panel');
    await moreControls(external);
    const modes = await sent('navigate', () => action('modes', external).click(), external);
    assert.equal(modes.page, 'modes');
    await sent('navigate', () => action('details', external).click(), external);
    const settings = await sent('navigate', () => action('settings').click());
    assert.equal(settings.page, 'settings');
    const virtual = await sent('navigate', () => action('virtual').click());
    assert.equal(virtual.page, 'virtual');
    await sent('pip', () => action('pip').click());
    passed('分辨率拖动松开后试用、显示器设置、虚拟屏和画中画入口');

    await action('map').click();
    const diagram = page.locator('#diagram');
    await diagram.waitFor();
    await diagram.scrollIntoViewIfNeeded();
    await checkWidth();
    const tile = async (d) => {
      const box = await diagram.locator('[data-tile="' + d.id + '"]').boundingBox();
      assert.ok(box);
      return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    };
    const start = await tile(internal);
    const anchor = await tile(external);
    await sent('arrange', async () => {
      const before = count('arrange');
      await page.mouse.move(start.x, start.y);
      await page.mouse.down();
      try {
        await page.mouse.move(anchor.x, anchor.y - 90, { steps: 8 });
        assert.equal(count('arrange'), before, 'write during preview');
      } finally {
        await page.mouse.up();
      }
    }, internal);
    assert.equal(internal.y + internal.h, external.y, 'secondary must snap above main');
    assert.ok(internal.x < external.x + external.w && internal.x + internal.w > external.x);
    await action('undo').waitFor();
    assert.ok((await tile(internal)).y < (await tile(external)).y, 'preview not updated');
    await sent('arrange', () => action('undo').click(), internal);
    await action('undo').waitFor({ state: 'hidden' });
    assert.equal(internal.x, external.x + external.w);
    assert.equal(internal.y, external.y);
    const arrange = await sent('navigate', () => action('arrange').click());
    assert.equal(arrange.page, 'arrange');
    await action('mirror').click();
    await sent('mirror', () => action('duplicate').click(), internal);
    assert.equal(internal.mirror, external.id);
    await eventually(() => action('extend').isEnabled(), 'mirror change still busy');
    await blockedMain(external);
    await sent('mirror', () => action('extend').click(), internal);
    assert.equal(internal.mirror, null);
    await checkWidth();
    passed('内嵌排列拖动贴边、打开完整排列面板和复制与扩展切换');

    await open(internal);
    desk.trial.remaining = 7000;
    await reload();
    await status('试用');
    for (const d of [internal, external]) {
      assert.ok(await slider(d, 'brightness').isDisabled());
      assert.ok(await slider(d, 'resolution').isDisabled());
      assert.ok(await action('power', d).isDisabled());
    }
    desk.trial.remaining = null;
    await reload();
    assert.ok(await slider(internal, 'brightness').isEnabled());
    passed('分辨率试用期间锁定滑杆与电源，试用结束后恢复');

    desk.fail.disconnect = '模拟关闭失败';
    await sent('disconnect', () => action('power', internal).click(), internal);
    await status(desk.fail.disconnect);
    await eventually(() => action('power', internal).isEnabled(), 'power button was not restored');
    delete desk.fail.disconnect;
    assert.equal(desk.displays.length, 2);
    await open(internal);
    await sent('disconnect', () => action('power', internal).click(), internal);
    await action('reconnect').waitFor();
    await card(internal).waitFor({ state: 'hidden' });
    await eventually(() => action('reconnect').isEnabled(), 'reconnect still busy');
    await blockedMain(external);
    assert.equal(desk.suspended.length, 1);
    await sent('reconnect', () => action('reconnect').click(), internal);
    await card(internal).waitFor();
    await moreControls(internal);
    await sent('main', () => action('main', internal).click(), internal);
    await open(internal);
    await card(internal).locator('strong').waitFor();
    await eventually(() => action('power', internal).isEnabled(), 'switch disabled after swap');
    await beginMainOff(internal, external);
    await mainRoundTrip(internal, external);
    await open(external);
    await sent('disconnect', () => action('power', external).click(), external);
    await action('reconnect').waitFor();
    await moreTools('reconnect-all');
    await sent('reconnect', () => action('reconnect-all').click(), external);
    await card(external).waitFor();
    assert.equal(desk.suspended.length, 0);
    passed('副屏关闭失败、离线行单独恢复、互换主屏及全部恢复');

    external.name = '长名称测试 <b>不可解析</b> ' + '显示器'.repeat(15);
    external.offReason = '模拟不可用';
    await reload();
    await open(external);
    assert.ok(await action('power', external).isDisabled());
    await blockedMain(internal);
    assert.equal(await card(external).locator('b:has-text("不可解析")').count(), 0);
    await checkWidth();
    desk.displays.splice(desk.displays.indexOf(external), 1);
    await reload();
    await expanded(internal);
    await blockedMain(internal);
    assert.equal(await page.locator('[data-screen]').count(), 1);
    await checkWidth();
    await sent('closeMenu', () => page.keyboard.press('Escape'));
    await sent('quitMenu', () => action('quit').click());
    passed('重新载入、不可操作设备、长名称转义和单屏布局');
  } finally {
    if (issues.length) console.error('Bridge or page errors:', issues);
    await context.close();
  }
}

(async () => {
  fs.mkdirSync(output, { recursive: true });
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  try {
    await run(browser);
  } finally {
    await browser.close();
  }
})().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
