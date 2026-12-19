'use strict';

// Coordinates stay in the desktop's original frame, including when the user
// drags the primary display. The native commit rebases the other origins.
function snapPosition(screens, id, x, y, tolerance = 0) {
  const round = (v) => Math.round(v) || 0;
  const moving = screens.find((s) => s.id === id);
  if (!moving) return { x: round(x), y: round(y) };
  const original = { x: moving.x, y: moving.y };
  const fixed = screens.filter((s) => !s.mirror && s.id !== id && s.w > 0 && s.h > 0);
  if (moving.mirror || !fixed.length || !Number.isFinite(x) || !Number.isFinite(y)) return original;

  // A usable passage is normally 64 points wide. Keep the same behavior
  // on miniature displays without taking more than a quarter of an edge.
  const passage = (a, b) => Math.min(64, Math.ceil(Math.min(a, b) / 4));
  function contact(a, b) {
    const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x);
    const h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
    if (w > 0 && h > 0) return -1; // overlap
    if (w === 0 && h > 0) return h >= passage(a.h, b.h) ? 2 : 1;
    if (h === 0 && w > 0) return w >= passage(a.w, b.w) ? 2 : 1;
    return 0; // a single corner isn't a passage
  }

  // Removing the dragged display can split a row into multiple islands.
  // Compute these once and prefer placements that link all of them again.
  const group = new Map();
  let groups = 0;
  for (const seed of fixed) {
    if (group.has(seed)) continue;
    const stack = [seed];
    group.set(seed, groups);
    while (stack.length) {
      const s = stack.pop();
      for (const t of fixed) {
        if (!group.has(t) && contact(s, t) > 0) {
          group.set(t, groups);
          stack.push(t);
        }
      }
    }
    groups++;
  }
  const primary = group.get(fixed.find((s) => s.main));
  function quality(point) {
    const rect = { ...point, w: moving.w, h: moving.h };
    const links = Array(groups).fill(0);
    for (const s of fixed) {
      const c = contact(rect, s);
      if (c < 0) return -1;
      links[group.get(s)] = Math.max(links[group.get(s)], c);
    }
    // Every additional linked island outranks all passage-width bonuses.
    // If the original desktop has irreparable gaps, favor the main island.
    const connected = links.filter(Boolean).length;
    const wide = links.filter((v) => v === 2).length;
    return connected * (groups + 1) * 2 + wide * 2 + (links[primary] ? 1 : 0);
  }

  // For a given edge, legal positions along it form intervals. The nearest
  // point is either the pointer projection or a boundary where an obstacle
  // starts/ends, a contact appears/disappears or reaches the desired width.
  function stops(axis, size, pointer) {
    const values = new Set([round(pointer)]);
    for (const s of fixed) {
      const before = s[axis] - moving[size];
      const after = s[axis] + s[size];
      for (const inset of [0, 1, passage(s[size], moving[size])]) {
        values.add(before + inset);
        values.add(after - inset);
      }
    }
    return values;
  }
  const xs = stops('x', 'w', x);
  const ys = stops('y', 'h', y);
  let best;
  function edge(s, axis, size, at, values) {
    const start = s[axis];
    const end = start + s[size];
    for (const v of values) {
      if (v <= start - moving[size] || v >= end) continue;
      const p = axis === 'x' ? { x: v, y: at } : { x: at, y: v };
      const rank = quality(p);
      if (rank <= 0) continue;
      const distance = (p.x - x) ** 2 + (p.y - y) ** 2;
      const change = (p.x - moving.x) ** 2 + (p.y - moving.y) ** 2;
      if (
        !best ||
        rank > best.rank ||
        (rank === best.rank &&
          (distance < best.distance || (distance === best.distance && change < best.change)))
      ) {
        best = { p, rank, distance, change, guides: [] };
      }
      // A notch may touch two displays at once. Consider guides from both.
      if (best.p.x === p.x && best.p.y === p.y) {
        const last = end - moving[size];
        const pointer = axis === 'x' ? x : y;
        for (const value of [start, last, round((start + last) / 2)]) {
          const gap = Math.abs(value - pointer);
          if (gap <= tolerance) best.guides.push({ axis, value, gap });
        }
      }
    }
  }
  for (const s of fixed) {
    edge(s, 'y', 'h', s.x - moving.w, ys);
    edge(s, 'y', 'h', s.x + s.w, ys);
    edge(s, 'x', 'w', s.y - moving.h, xs);
    edge(s, 'x', 'w', s.y + s.h, xs);
  }
  if (!best) return original;

  // Apply alignment after selecting the edge so magnets don't make the
  // cursor jump to an adjacent side. Never snap through an obstacle.
  const { p, guides, rank } = best;
  guides.sort((a, b) => a.gap - b.gap);
  for (const { axis, value } of guides) {
    const aligned = { ...p, [axis]: value };
    if (quality(aligned) === rank) return aligned;
  }
  return p;
}

function desktopSnapshot(displays) {
  return displays
    .map(({ id, uuid, x, y, w, h, main, mirror }) => ({
      id,
      uuid,
      x,
      y,
      w,
      h,
      main,
      mirror: mirror ?? null,
    }))
    .sort((a, b) => a.id - b.id);
}

function matchesDrop(after, screen, params) {
  return (
    params.screens.length === after.length &&
    params.screens.every((before, i) => {
      const next = after[i];
      if (
        before.uuid !== next.uuid ||
        before.id !== next.id ||
        before.main !== next.main ||
        before.mirror !== next.mirror
      )
        return false;
      if (before.mirror) return true;
      const base = before.id === screen.id ? params : before;
      return (
        next.x === base.x - (screen.main ? params.x : 0) &&
        next.y === base.y - (screen.main ? params.y : 0)
      );
    })
  );
}
