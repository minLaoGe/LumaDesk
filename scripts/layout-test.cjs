'use strict';

// node scripts/layout-test.cjs — no app, browser or live displays needed.
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const test = require('node:test');
const source = readFileSync(join(__dirname, '..', 'ui/layout.js'), 'utf8');
const snap = new Function(source + '\nreturn snapPosition;')();
const panel = (id, x, y, w, h, extra = {}) =>
  Object.freeze({ id, x, y, w, h, main: id === 1, mirror: null, ...extra });
const desktop = Object.freeze([panel(1, 0, 0, 1920, 1080), panel(2, -1728, 0, 1728, 1117)]);

test('dragging to any side closes gaps and permits offsets', () => {
  assert.deepEqual(snap(desktop, 2, -1701, 147, 10), { x: -1728, y: 147 });
  assert.deepEqual(snap(desktop, 2, 1999, 190, 10), { x: 1920, y: 190 });
  assert.deepEqual(snap(desktop, 2, 410, -1024, 10), { x: 410, y: -1117 });
  assert.deepEqual(snap(desktop, 2, -420, 1333, 10), { x: -420, y: 1080 });
  assert.deepEqual(snap(desktop, 2, 1900.25, 110.6), { x: 1920, y: 111 });
});

test('nearest edge, center and far edge guides honor the desktop point tolerance', () => {
  for (const [y, expected] of [[7, 0], [8, 8], [-21, -18], [-32, -37], [-46, -46]]) {
    assert.deepEqual(snap(desktop, 2, 1920, y, 7), { x: 1920, y: expected });
  }
  for (const [x, expected] of [[-7, 0], [102, 96], [187, 192], [120, 120]]) {
    assert.deepEqual(snap(desktop, 2, x, 1082, 7), { x: expected, y: 1080 });
  }
  // When several guides qualify, take the closest, including for a taller mover.
  assert.deepEqual(snap(desktop, 2, 1920, -33, 70), { x: 1920, y: -37 });
});

test('moving the main display returns the old desktop coordinates without rebasing', () => {
  assert.deepEqual(snap(desktop, 1, -3670, 160, 10), { x: -3648, y: 160 });
  assert.deepEqual(snap(desktop, 1, -1729, 1104, 10), { x: -1728, y: 1117 });
  assert.deepEqual(snap(desktop, 1, -1824, -1162, 10), { x: -1824, y: -1080 });
});

test('mirror followers are neither obstacles nor draggable screens', () => {
  const clone = panel(3, 1920, 0, 1920, 1080, { mirror: 1 });
  const screens = Object.freeze([...desktop, clone]);
  assert.deepEqual(snap(screens, 2, 1940, 0, 10), { x: 1920, y: 0 });
  assert.deepEqual(snap(screens, 3, 0, 20), { x: 1920, y: 0 });
  assert.deepEqual(snap([desktop[0], clone], 1, 900, 100), { x: 0, y: 0 });
  assert.deepEqual(snap(desktop, 2, NaN, 100), { x: -1728, y: 0 });
});

test('a corner alone cannot trap the pointer on a disconnected display', () => {
  assert.deepEqual(snap(desktop, 2, 1920, 1040), { x: 1920, y: 1016 });
  assert.deepEqual(snap(desktop, 2, 1895, 1080), { x: 1856, y: 1080 });
});

test('a blocked edge slides to a free corner without alignment causing overlap', () => {
  const screens = [panel(1, 0, 0, 400, 400), panel(2, 400, 0, 400, 200), panel(3, -120, 0, 120, 160)];
  assert.deepEqual(snap(screens, 3, 402, 187, 60), { x: 400, y: 200 });
  assert.deepEqual(snap(screens, 3, 400, 200, 60), { x: 400, y: 200 });
  assert.deepEqual(snap(screens, 3, 790, 50, 12), { x: 800, y: 40 });
  assert.deepEqual(snap(screens, 3, 686, 198, 12), { x: 680, y: 200 });
});

test('moving the middle screen preserves both routes, including a narrow bridge', () => {
  const screens = [panel(1, 0, 0, 100, 100), panel(2, 100, 0, 100, 100), panel(3, 200, 0, 100, 100)];
  assert.deepEqual(snap(screens, 2, 320, 20), { x: 100, y: 20 });
  assert.deepEqual(snap(screens, 2, 100, -130), { x: 100, y: -75 });
  const narrow = [screens[0], screens[1], panel(3, 200, 190, 100, 100)];
  const p = snap(narrow, 2, 500, 300, 100);
  assert.equal(p.x, 100);
  assert.ok(p.y > 90 && p.y < 100);
});

test('recover disconnected islands when possible and prefer the main group on an otherwise equal tie', () => {
  const origin = panel(1, 0, 0, 400, 400);
  const mover = panel(3, 0, 700, 500, 300);
  const bridge = [origin, panel(2, 900, 0, 400, 400), mover];
  assert.deepEqual(snap(bridge, 3, 1700, 20), { x: 400, y: 20 });
  const disconnected = [origin, panel(2, 5000, 0, 400, 400), mover];
  assert.deepEqual(snap(disconnected, 3, 5410, 20), { x: 400, y: 20 });
});

test('four-screen sweep keeps all monitors reachable and never overlaps', () => {
  const screens = Object.freeze([
    panel(1, 0, 0, 1920, 1080),
    panel(2, -1728, 0, 1728, 1117),
    panel(3, 1920, 80, 1600, 900),
    panel(4, 320, -720, 1280, 720),
  ]);
  for (const moving of screens) {
    for (let x = -4000; x <= 4000; x += 419) {
      for (let y = -2700; y <= 2600; y += 467) {
        const point = snap(screens, moving.id, x, y, 42);
        assert.ok(Number.isInteger(point.x) && Number.isInteger(point.y));
        const all = screens.map((s) => (s === moving ? { ...s, ...point } : s));
        const seen = new Set([all[0]]);
        for (const a of seen) {
          for (const b of all) {
            if (a === b) continue;
            const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x);
            const h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
            assert.ok(w <= 0 || h <= 0);
            if ((w === 0 && h >= 64) || (h === 0 && w >= 64)) seen.add(b);
          }
        }
        assert.equal(seen.size, all.length);
      }
    }
  }
});
