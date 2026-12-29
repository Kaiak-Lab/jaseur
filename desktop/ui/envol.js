// The bird that waits on a progress bar, then flies away. Drawn on a canvas over the whole window:
// it never blocks a click. The wings are a small 3D skeleton (shoulder, elbow, wrist) seen from the side.
//   bird.perch(node)  sits on top of an element until told otherwise
//   bird.takeOff()    sings, then flies away; true if a bird was perched
//   bird.flyBy()      crosses the window
//   bird.hide()       removes a perched bird; one already in the air finishes its flight
const bird = (() => {
  const RAD = Math.PI / 180;
  const COLOR = {
    tan: "#cf9768", back: "#b97f58", belly: "#efc064", mask: "#1b2f40", beak: "#2c4350", leg: "#33434b", farLeg: "#25343b",
    above: ["#33505a", "#4a6b70", "#6d8a86"], below: ["#6f8a8c", "#8ba3a0", "#a9bab3"],
    wax: "#d8432a", tail: "#56696b", tailLight: "#5f7374", tip: "#f3bd3f", coral: "#ee7a5b",
  };

  // Take-off, in seconds. Before 0 the bird is perched. Lengths: 200 units from beak to tail, y goes up,
  // and the feet are at the origin until OFF.
  const PUSH = 0.35, OPEN = 0.385, OFF = 0.48;
  const BEATS = 4.5; // wing beats per second
  const PERCHED = [-12, 62], LOW = [-16, 45], LEAVING = [12, 82], SPEED = [330, 430];

  const clamp = x => Math.min(1, Math.max(0, x));
  const mix = (a, b, x) => a + (b - a) * x;
  const ease = (t, from, to) => { const x = clamp((t - from) / (to - from)); return x * x * (3 - 2 * x); };
  const turn = (x, y, a) => [x * Math.cos(a) - y * Math.sin(a), x * Math.sin(a) + y * Math.cos(a)];
  const wave = t => Math.sin((t - OFF) * BEATS * 2 * Math.PI);

  // The way through the air, computed once: each downstroke lifts and pushes the body.
  const RATE = 240;
  const way = [[...LEAVING]];
  for (let i = 1; i < 12 * RATE; i++) {
    const u = i / RATE, w = Math.sin(u * BEATS * 2 * Math.PI), [x, y] = way[i - 1];
    way.push([
      x + (560 - 230 * Math.exp(-u / 0.45) + 45 * w) / RATE,
      y + (200 + 230 * Math.exp(-u / 0.2) - 60 * Math.exp(-(((u - 0.2) / 0.1) ** 2)) + 110 * w) / RATE,
    ]);
  }

  function bodyAt(t, rest) {
    if (t >= OFF) return way[Math.min(way.length - 1, Math.round((t - OFF) * RATE))];
    const crouch = ease(t, 0, 0.27);
    const at = [mix(PERCHED[0], LOW[0], crouch), mix(PERCHED[1], LOW[1], crouch) + Math.sin(rest * 5) * 0.5];
    if (t <= PUSH) return at;
    // The legs push: from standing still to the speed of the flight.
    const time = OFF - PUSH, u = (t - PUSH) / time;
    return at.map((v, i) => v + (LEAVING[i] - v) * u * u * (3 - 2 * u) + SPEED[i] * time * (u * u * u - u * u));
  }

  function wingAt(t) {
    const u = t - OFF + 0.015;
    if (u <= 0) {
      const open = ease(t, PUSH - 0.05, OFF - 0.01);
      return { fold: open, arm: mix(-80, 68, open) * RAD, hand: mix(-80, 60, open) * RAD, twist: 14 * open * RAD, sweep: -16 * open * RAD, bend: 0 };
    }
    // The downstroke is a little longer; on the way up the wing half closes. The hand follows the arm.
    const DOWN = 0.54;
    const stroke = lag => {
      if (u * BEATS < lag) return { high: 1, down: 0, up: 0 };
      const p = (u * BEATS - lag) % 1;
      if (p < DOWN) return { high: Math.cos(p / DOWN * Math.PI), down: Math.sin(p / DOWN * Math.PI), up: 0 };
      const q = (p - DOWN) / (1 - DOWN) * Math.PI;
      return { high: -Math.cos(q), down: 0, up: Math.sin(q) };
    };
    const arm = stroke(0), hand = stroke(0.09), reach = 56 * mix(1, 0.8, ease(u, 0.3, 1.2));
    return {
      fold: 1 - 0.62 * arm.up,
      arm: (12 + reach * arm.high) * RAD,
      hand: (12 + reach * hand.high - 22 * arm.up) * RAD,
      twist: (24 * arm.up - 13 * arm.down) * RAD,
      sweep: (6 * arm.down - 14 * arm.high) * RAD,
      bend: arm.down * 0.0016 - arm.up * 0.0012,
    };
  }

  const blend = (a, b, k) => {
    const [p, q] = [a, b].map(c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16)));
    return `rgb(${p.map((v, i) => Math.round(mix(v, q[i], k)))})`;
  };

  function drawWing(g, center, pitch, wing, side) {
    const { fold, arm, hand, twist, sweep, bend } = wing;
    const toward = (length, degrees) => turn(length, 0, degrees * RAD);
    const elbow = toward(25, mix(-72, -28, fold)), fore = toward(33, mix(62, 24, fold));
    const wrist = [elbow[0] + fore[0], elbow[1] + fore[1]];
    const handAngle = mix(-84, -14, fold), palm = toward(22, handAngle), end = [wrist[0] + palm[0], wrist[1] + palm[1]];

    // From the plane of the wing (along it, across it, out of it) to the screen.
    // `follow` says how much a point moves with the hand rather than with the arm.
    const project = (along, across, out, follow) => {
      [across, out] = turn(across, out, twist);
      const inner = Math.min(along, wrist[0]), outer = along - inner, a = mix(arm, hand, follow);
      let y = inner * Math.sin(arm) + outer * Math.sin(a) + out * Math.cos(arm);
      let z = inner * Math.cos(arm) + outer * Math.cos(a) - out * Math.sin(arm);
      let x = across * Math.cos(sweep) + z * Math.sin(sweep);
      z = z * Math.cos(sweep) - across * Math.sin(sweep);
      [x, y] = turn(x + 21, y + 10, pitch);
      z = (z + 11) * side;
      return [center[0] + x * 0.98 - z * 0.2, center[1] + y * 0.96 - z * 0.3];
    };

    // Which face of the wing is turned to us?
    const a = project(0, 0, 0, 0), b = project(...wrist, 0, 0), c = project(wrist[0] / 2, -50, 0, 0);
    const above = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) * side < 0;
    const shades = above ? COLOR.above : COLOR.below;

    const OUTLINE = [[0, 0.35], [0.35, 0.55], [0.75, 0.52], [0.94, 0.3], [1, 0], [0.93, -0.34], [0.72, -0.52], [0.35, -0.5], [0, -0.35]];
    const feather = (x, y, degrees, length, width, follow, color, waxy) => {
      const [dx, dy] = toward(1, degrees);
      const at = (l, w) => project(x + dx * l * length - dy * w * width, y + dy * l * length + dx * w * width, bend * (l * length) ** 2, follow);
      g.beginPath();
      for (const [l, w] of OUTLINE) g.lineTo(...at(l, w));
      g.closePath();
      g.fillStyle = g.strokeStyle = color;
      g.lineWidth = 1.6;
      g.fill();
      g.stroke();
      if (!waxy) return;
      g.beginPath();
      g.moveTo(...at(0.99, 0));
      g.lineTo(...at(0.9, 0));
      g.strokeStyle = COLOR.wax;
      g.lineWidth = 4;
      g.stroke();
    };

    // Long feathers first, then two shorter and lighter rows over them.
    const HAND = [80, 87, 89, 86, 80, 73, 67, 62, 58];
    for (const [row, [length, width]] of [[1, 1], [0.52, 1.25], [0.3, 1.4]].entries()) {
      const next = shades[Math.min(2, row + 1)];
      HAND.forEach((l, i) => {
        const q = i / 8;
        feather(mix(end[0], wrist[0], q), mix(end[1], wrist[1], q), mix(handAngle, mix(-90, -82, fold), q ** 0.85),
          l * length, mix(8.5, 12, q) * width, 1 - q * 0.75, blend(shades[row], next, i % 2 * 0.16 + q * 0.1));
      });
      for (let i = 0; i < 8; i++) {
        const q = i / 7;
        feather(mix(wrist[0], elbow[0] * 0.35, q), mix(wrist[1], elbow[1] * 0.5, q), mix(mix(-91, -84, fold), mix(-86, -100, fold), q),
          mix(57, 50, q) * length, 13 * width, (1 - q) * 0.25, blend(shades[row], next, 0.12 + i % 2 * 0.16), row === 0 && i < 5 && above);
      }
    }
    g.beginPath();
    g.moveTo(...project(elbow[0] * 0.45, elbow[1] * 0.45, 0, 0));
    g.lineTo(...project(mix(elbow[0], wrist[0] * 0.45, fold), mix(elbow[1], wrist[1] * 0.5 - 2, fold), 0, 0));
    g.lineTo(...project(...wrist, 0, 0));
    g.lineTo(...project(...end, 0, 1));
    g.strokeStyle = shades[2];
    g.lineWidth = 9;
    g.stroke();
  }

  // A shape made of a start, then lines (2 numbers) and curves (6 numbers).
  function shape(g, color, start, ...parts) {
    g.beginPath();
    g.moveTo(...start);
    for (const p of parts) p.length === 2 ? g.lineTo(...p) : g.bezierCurveTo(...p);
    g.closePath();
    g.fillStyle = color;
    g.fill();
  }

  // Against the body the wing is a simple shape; it turns on edge just before the real one opens.
  function drawClosedWing(g, center, pitch, t) {
    const edge = ease(t, PUSH - 0.06, OPEN);
    g.save();
    g.translate(...center);
    g.rotate(pitch + edge * 4 * RAD);
    g.translate(24, 4);
    g.scale(1, mix(1, 0.22, edge));
    g.translate(-24, -4);
    shape(g, COLOR.above[0], [31, 2], [29, 19, -2, 20, -28, 9], [-88, -11], [-60, -17, -34, -25, -6, -25], [18, -25, 33, -14, 31, 2]);
    shape(g, COLOR.above[1], [31, 2], [29, 19, -2, 20, -28, 9], [-56, -1], [-40, -9, -22, -14, -4, -16], [18, -20, 33, -12, 31, 2]);
    shape(g, COLOR.wax, [-56, -1], [-47, 2], [-38, -8], [-46, -5]);
    shape(g, COLOR.above[2], [31, 2], [29, 19, 4, 20, -14, 13], [-12, -2, 2, -12, 16, -17], [27, -15, 32, -7, 31, 2]);
    g.restore();
  }

  function drawLeg(g, center, pitch, t, shift, color) {
    const air = ease(t, OFF - 0.005, OFF + 0.1), tuck = ease(t, OFF + 0.12, OFF + 0.42);
    const h = turn(-6 + shift * 0.3, -25, pitch), hip = [center[0] + h[0], center[1] + h[1]];
    const back = turn(mix(-34, -50, tuck) + shift * 0.4, mix(-58, -23, tuck), pitch);
    const foot = [mix(shift, center[0] + back[0], air), mix(6, center[1] + back[1], air)];
    const THIGH = 24, SHIN = 27;
    const gap = Math.min(Math.hypot(foot[0] - hip[0], foot[1] - hip[1]), THIGH + SHIN - 0.5);
    const angle = Math.atan2(foot[1] - hip[1], foot[0] - hip[0])
      - Math.acos(clamp((THIGH ** 2 + gap ** 2 - SHIN ** 2) / (2 * THIGH * gap)));
    const joint = turn(THIGH, 0, angle);
    g.strokeStyle = color;
    g.lineWidth = 5;
    g.beginPath();
    g.moveTo(...hip);
    g.lineTo(hip[0] + joint[0], hip[1] + joint[1]);
    g.lineTo(...foot);
    g.stroke();
    g.lineWidth = 4;
    const curl = (tuck * 0.9 + air * 0.4) * 50;
    for (const [degrees, length] of [[-12, 13], [-38, 11], [205, 9]]) {
      const toe = turn(length, 0, (degrees - curl * (degrees < 90 ? 1 : -0.5)) * RAD + air * pitch);
      g.beginPath();
      g.moveTo(...foot);
      g.lineTo(foot[0] + toe[0], foot[1] + toe[1]);
      g.stroke();
    }
  }

  // `look` is what the head and tail do while perched; `rest` a clock for breathing.
  function draw(g, t, look, rest) {
    g.lineCap = g.lineJoin = "round";
    const center = bodyAt(t, rest), wing = wingAt(t);
    const crouch = ease(t, 0, 0.27), fly = ease(t, OFF, OFF + 0.5), beat = t > OFF ? wave(t) : 0;
    const pitch = (mix(mix(mix(50, 30, crouch), 46, ease(t, PUSH, OFF)), 17, fly) + beat * 2) * RAD;
    const inAir = t > OFF + 0.08;

    if (t > OPEN) drawWing(g, center, pitch, wing, -1);
    drawLeg(g, center, pitch, t, 9, COLOR.farLeg);
    if (inAir) drawLeg(g, center, pitch, t, -5, COLOR.leg); // the belly hides the top of the leg

    // Tail
    const spread = mix(1.5, 12, ease(t, PUSH, OFF)) * mix(1, 0.45, ease(t, OFF + 0.35, OFF + 0.9));
    const root = turn(-50, 2, pitch), tail = pitch + (crouch * (1 - fly) * 8 + beat * 3 - look.flick * 7) * RAD;
    for (const k of [-2, 2, -1, 1, 0]) {
      g.save();
      g.translate(center[0] + root[0], center[1] + root[1]);
      g.rotate(tail + Math.PI + k * spread * RAD);
      const band = (from, to, color) => {
        const a = mix(4, 7, from / 74), b = mix(4, 7, to / 74);
        g.beginPath();
        g.moveTo(from, -a);
        g.lineTo(to, -b);
        if (to > 70) g.quadraticCurveTo(to + 5, 0, to, b);
        else g.lineTo(to, b);
        g.lineTo(from, a);
        g.fillStyle = color;
        g.fill();
      };
      band(0, 56, k % 2 ? COLOR.tailLight : COLOR.tail);
      band(54, 66, COLOR.mask);
      band(65, 74, COLOR.tip);
      g.restore();
    }

    // Body: circles along a curved spine, from rump to head, so that the neck is always smooth.
    const on = (x, y, r) => { const p = turn(x, y, pitch); return [center[0] + p[0], center[1] + p[1], r]; };
    const neck = on(41, 6);
    const head = [
      neck[0] + mix(mix(8, 17, crouch), 25, fly) + look.x * (1 - fly),
      neck[1] + mix(mix(21, 15, crouch), 7, fly) - beat * 2, 21.5];
    const knots = [on(-62, 2, 6), on(-42, 1, 17), on(-12, -2, mix(31, 29, fly)), on(18, 0, mix(33, 30, fly)), on(40, 6, mix(27, 24, fly)), head];
    const spine = [];
    for (let i = 0; i < 90; i++) {
      const n = Math.floor(i / 18), u = i % 18 / 18;
      const [p, q, r, s] = [Math.max(0, n - 1), n, n + 1, Math.min(5, n + 2)].map(k => knots[k]);
      spine.push([0, 1, 2].map(k => 0.5 * (2 * q[k] + (r[k] - p[k]) * u + (2 * p[k] - 5 * q[k] + 4 * r[k] - s[k]) * u * u
        + (3 * q[k] - p[k] - 3 * r[k] + s[k]) * u * u * u)));
    }
    spine.push(head);
    const skin = new Path2D();
    for (const [x, y, r] of spine) {
      skin.moveTo(x + r, y);
      skin.arc(x, y, r, 0, 7);
    }
    g.fillStyle = COLOR.tan;
    g.fill(skin);
    g.save();
    g.clip(skin);
    // A colour from a line along the body (in radii from the spine) outwards.
    const side = (color, line, far, last) => {
      const point = (i, distance) => {
        const a = spine[Math.max(0, i - 1)], b = spine[Math.min(90, i + 1)], l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
        g.lineTo(spine[i][0] - (b[1] - a[1]) / l * distance, spine[i][1] + (b[0] - a[0]) / l * distance);
      };
      g.beginPath();
      for (let i = 0; i <= last; i++) point(i, line(i / 90) * spine[i][2]);
      for (let i = last; i >= 0; i--) point(i, far);
      g.fillStyle = color;
      g.fill();
    };
    side(COLOR.belly, q => mix(0.1, -1.15, clamp((q - 0.1) / 0.62) ** 1.6), -60, 66);
    side(COLOR.back, q => mix(0.25, 1.05, clamp(q / 0.86) ** 1.3), 60, 78);
    g.restore();

    // Head
    const song = look.song;
    g.save();
    g.translate(head[0], head[1]);
    g.rotate(mix(look.angle, 8, fly) * RAD);
    g.save();
    g.rotate(-mix(look.crest, -15, fly) * RAD);
    shape(g, COLOR.tan, [17, 13], [8, 26, -14, 28, -47, 33], [-36, 22, -28, 12, -20, 0]);
    g.restore();
    shape(g, COLOR.mask, [14, -4], [13, -13, 7, -19, -2, -20], [3, -13, 5, -8, 4, -3]);
    g.translate(17, 0);
    g.rotate(-song * 22 * RAD);
    shape(g, COLOR.beak, [-3, 2], [12, -1], [8, -4, 3, -6, -4, -6]);
    g.rotate(song * 30 * RAD);
    shape(g, COLOR.beak, [-3, 10], [5, 9, 11, 6, 15, -1], [9, 1, 2, 1, -4, 0]);
    g.rotate(-song * 8 * RAD);
    g.translate(-17, 0);
    shape(g, COLOR.mask, [18, 10], [9, 13, -7, 14, -27, 14], [-17, 10, -10, 6, -6, 1], [1, -3, 9, -3, 19, -1]);
    if (!look.blink) {
      g.fillStyle = "#0c161e";
      g.beginPath();
      g.arc(5, 5, 4.6, 0, 7);
      g.fill();
      g.fillStyle = "#fff";
      g.beginPath();
      g.arc(6.6, 6.8, 1.7, 0, 7);
      g.fill();
    }
    g.restore();
    if (song > 0.05) { // the three bars of the logo
      g.globalAlpha = Math.min(1, song * 2);
      g.lineWidth = 5;
      for (const [x, height, color] of [[52, 9, COLOR.mask], [63, 18, COLOR.coral], [74, 9, COLOR.mask]]) {
        const half = height * (0.4 + 0.6 * song);
        g.beginPath();
        g.moveTo(head[0] + x, head[1] + 6 - half);
        g.lineTo(head[0] + x, head[1] + 6 + half);
        g.strokeStyle = color;
        g.stroke();
      }
      g.globalAlpha = 1;
    }

    if (!inAir) drawLeg(g, center, pitch, t, -5, COLOR.leg);
    if (t > OPEN) drawWing(g, center, pitch, wing, 1);
    else drawClosedWing(g, center, pitch, t);
  }

  // While perched: still most of the time, with quick moves of the head, blinks and flicks of the tail.
  const calm = { angle: 4, x: 0, crest: 0 };
  let look, from, to, since, nextMove, nextBlink, nextFlick;
  const between = (a, b) => a + Math.random() * (b - a);
  const lookAt = (target, now) => { from = { ...look }; to = target; since = now; };
  function settle() {
    look = { ...calm, song: 0, blink: false, flick: 0 };
    from = to = calm;
    since = 0;
    nextMove = 0.6;
    nextBlink = 1.4;
    nextFlick = 2.5;
  }
  function live(now, waiting) {
    if (waiting && now > nextMove) {
      lookAt({ angle: between(-10, 16), x: between(-4, 4), crest: between(-5, 7) }, now);
      nextMove = now + (Math.random() < 0.35 ? between(0.25, 0.5) : between(0.9, 2.8));
    }
    const k = ease(now, since, since + 0.08);
    for (const part of ["angle", "x", "crest"]) look[part] = mix(from[part], to[part], k);
    if (now > nextBlink + 0.09) nextBlink = now + between(1.5, 4.5);
    look.blink = now > nextBlink;
    if (now > nextFlick + 0.29) nextFlick = now + between(3, 8);
    look.flick = now > nextFlick ? Math.max(0, Math.sin((now - nextFlick) * 22)) : 0;
  }

  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const SING = 0.8; // seconds between takeOff() and the crouch
  let canvas, g, mode = "none", node, scale, spot, rest, leaving, last, request;

  function place() {
    // Its feet stay on the element, even when the page scrolls or the window changes size.
    const box = node.getBoundingClientRect();
    spot = [box.left + 130 * scale, box.top + 2];
  }

  function paint(t) {
    const ratio = devicePixelRatio || 1, width = Math.round(innerWidth * ratio), height = Math.round(innerHeight * ratio);
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
    }
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.clearRect(0, 0, width, height);
    g.setTransform(scale * ratio, 0, 0, -scale * ratio, spot[0] * ratio, spot[1] * ratio);
    draw(g, t, look, rest);
  }

  function frame(now) {
    request = requestAnimationFrame(frame);
    const passed = last === undefined ? 0 : (now - last) / 1000;
    if (mode === "perched" && last !== undefined && passed < 0.03) return; // 30 images a second are enough to wait
    last = now;
    const step = Math.min(0.05, passed);
    rest += step;
    if (mode === "perched") {
      place();
      live(rest, true);
      return paint(-1);
    }
    leaving += step;
    if (leaving < OFF && node) place();
    live(rest, false);
    look.song = leaving < -0.1 ? Math.max(0, Math.sin((leaving + SING) / (SING - 0.1) * Math.PI * 3)) ** 0.6 : 0;
    if (leaving >= -0.05 && to !== up) lookAt(up, rest);
    paint(leaving);
    const [x, y] = bodyAt(leaving, 0);
    if (leaving > OFF && (spot[0] + (x - 140) * scale > innerWidth || spot[1] - (y - 120) * scale < 0)) stop();
  }
  const up = { angle: 20, x: -2, crest: -6 };

  function start(next) {
    if (!canvas) {
      canvas = document.createElement("canvas");
      canvas.className = "bird-canvas";
      canvas.setAttribute("aria-hidden", "true");
      document.body.append(canvas);
      g = canvas.getContext("2d");
    }
    canvas.hidden = false;
    cancelAnimationFrame(request);
    mode = next;
    last = undefined;
    rest = 0;
    settle();
    if (!still.matches) request = requestAnimationFrame(frame);
  }

  function stop() {
    cancelAnimationFrame(request);
    mode = "none";
    node = undefined;
    if (canvas) canvas.hidden = true;
  }

  function perch(on) {
    if (mode !== "perched" || node !== on) {
      node = on;
      scale = 0.62;
      start("perched");
    }
    if (still.matches) {
      place();
      paint(-1);
    }
  }

  function takeOff() {
    if (mode !== "perched") return false;
    if (still.matches) {
      stop();
      return false;
    }
    mode = "leaving";
    leaving = -SING;
    lookAt({ angle: 14, x: 3, crest: 6 }, rest);
    return true;
  }

  function flyBy() {
    if (still.matches || mode === "leaving") return;
    node = undefined;
    scale = 0.8;
    start("leaving");
    leaving = OFF + 0.7; // already in full flight, just outside the window
    const [x, y] = bodyAt(leaving, 0);
    spot = [-(x + 110) * scale, innerHeight * 0.72 + y * scale];
  }

  function hide() {
    if (mode === "perched" || (mode === "leaving" && leaving < OFF)) stop();
  }

  return { perch, takeOff, flyBy, hide };
})();
