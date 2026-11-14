<template>
  <Teleport to="body">
    <div v-if="enabled" class="custom-cursor-layer" :class="{ text: overText }" aria-hidden="true">
      <!-- 速度拖尾：静止时完全透明，不参与合成 -->
      <div
        v-for="(t, i) in trail"
        :key="i"
        :ref="(el) => setTrailRef(el as HTMLElement | null, i)"
        class="cc-trail"
        :style="{ width: `${t.size}px`, height: `${t.size}px` }"
      ></div>

      <!-- 点击波纹 -->
      <span ref="rippleRef" class="cc-ripple"></span>

      <!-- 精确指针：箭头尖严格对齐系统热点，视觉误判的根治 -->
      <div ref="pointerRef" class="cc-pointer" :class="{ hovering, pressing, hidden: !visible }">
        <svg class="cc-arrow" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
          <path class="cc-arrow-fill" d="M4.6 2.6 20 11.6 12.9 13.3 9.2 20.4 Z" />
        </svg>
        <svg class="cc-pen" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
          <path class="cc-arrow-fill" d="M3.4 20.6 5.4 15 15.4 5 19 8.6 9 18.6 Z" />
        </svg>
      </div>

      <!-- 热点环：明确告诉用户「点这里」 -->
      <div ref="dotRef" class="cc-hotspot" :class="{ hovering, hidden: !visible }"></div>

      <!-- 小猫学长：头部按 UpCat logo 1:1 复刻（宽扁圆脸 + 圆角大耳 + 大粉内耳 / 点点眼 / 大腮红 / 叼草叶），
           双手竖举一本书、书脊正对屏幕，书脊上竖排书名《无情道》 -->
      <div ref="mascotRef" class="cc-mascot" :class="{ hovering, pressing, hidden: !visible || overText }">
        <svg class="cc-cat" viewBox="0 0 64 64" xmlns="http://www.w3.org/2000/svg">
          <ellipse class="cc-shadow" cx="32" cy="60.5" rx="12" ry="2" />
          <g class="cc-tail">
            <path class="cc-tail-line" d="M46 58.4c5.8-.4 8.2-3.8 6-6.6" />
            <path class="cc-tail-fill" d="M46 58.4c5.8-.4 8.2-3.8 6-6.6" />
          </g>
          <!-- 头：logo 1:1 轮廓 —— 圆角大耳 + 两耳间宽平顶 + 宽扁脸颊大弧底
               整组按 0.93 缩放（围绕头部中心 32,30），头略小一点、书与爪子保持原尺寸 -->
          <g transform="translate(32 30) scale(0.93) translate(-32 -30)">
            <path class="cc-head" d="M13.4 22
              C13.8 16.5 14.4 11 15.8 8.6
              C16.4 7.6 17.6 7.7 18.4 8.6
              C21 11.4 23.6 14.6 26 16.6
              C28.6 15.9 31.2 15.7 32 15.7
              C32.8 15.7 35.4 15.9 38 16.6
              C40.4 14.6 43 11.4 45.6 8.6
              C46.4 7.7 47.6 7.6 48.2 8.6
              C49.6 11 50.2 16.5 50.6 22
              C52.6 25.4 53.4 29.6 52.6 33.8
              C51 41.4 43 48.6 32 48.6
              C21 48.6 13 41.4 11.4 33.8
              C10.6 29.6 11.4 25.4 13.4 22 Z" />
            <!-- 大粉内耳（logo 内耳几乎填满耳朵） -->
            <path class="cc-ear-in" d="M17.3 12 C19.4 14.7 21.7 16.9 24.3 18.7 C21.6 19.6 18.4 17.4 16.5 13.6 Z" />
            <path class="cc-ear-in" d="M46.7 12 C44.6 14.7 42.3 16.9 39.7 18.7 C42.4 19.6 45.6 17.4 47.5 13.6 Z" />
            <circle class="cc-blush" cx="18.8" cy="39.5" r="3" />
            <circle class="cc-blush" cx="41.6" cy="37.8" r="3.9" />
            <g class="cc-eyes">
              <circle class="cc-eye" cx="25.7" cy="34.5" r="1.35" />
              <circle class="cc-eye" cx="38.3" cy="34.5" r="1.35" />
            </g>
            <g class="cc-happy">
              <path d="M24.4 35.2c.7-1.2 2.1-1.2 2.8 0" />
              <path d="M36.9 35.2c.7-1.2 2.1-1.2 2.8 0" />
            </g>
            <!-- 叼着的草叶（从嘴部横向左伸 + 左下分叉，logo 同款竹叶笔触） -->
            <path class="cc-grass" d="M31 36.4 C24 36.6 15.4 37.6 8.6 38.9 C13.8 40.4 24 39.8 31 38.2 Z" />
            <path class="cc-grass" d="M30.6 37.4 C26.6 38.6 22.4 40.8 19.6 43.4 C23.4 42.2 28 40 30.9 38.6 Z" />
          </g>
          <!-- 竖举的书：书脊正对屏幕，书腰条上竖排《无情道》 -->
          <rect class="cc-book" x="23.4" y="44.5" width="17.2" height="15.5" rx="2" />
          <rect class="cc-spine" x="29.4" y="46" width="5.2" height="12.5" rx="0.9" />
          <rect class="cc-clasp" x="30.6" y="46.6" width="2.8" height="1.9" rx="0.5" />
          <g class="cc-book-text">
            <text x="32" y="51.4" text-anchor="middle">无</text>
            <text x="32" y="54.4" text-anchor="middle">情</text>
            <text x="32" y="57.4" text-anchor="middle">道</text>
          </g>
          <!-- 双爪扒着书上缘 -->
          <circle class="cc-paw" cx="21.8" cy="45.6" r="2.2" />
          <circle class="cc-paw" cx="42.2" cy="45.6" r="2.2" />
        </svg>
      </div>
    </div>
  </Teleport>
</template>

<script setup lang="ts">
/**
 * 全局自定义光标 —— 「猫爪指针 + 小猫学长伙伴」
 * 小猫按 UpCat logo 还原：椭圆脸 + 小尖耳 + 炭色粗描边、点点眼、粉腮粉耳、
 * 嘴里叼草叶、双手扒着打开的深蓝书（挡住身体），右页书名《无情道》；hover 时眯眼 ^^。
 * 三种状态（解决视觉误判）：
 * - 默认：白色猫爪箭头，箭头尖严格对齐系统热点（0 偏移），热点环标出「点这里」
 * - 点击（可点元素）：箭头染主题色 + 热点环脉冲一次；小猫睁 ^^ 眼、帽子倾斜
 * - 输入（文本区）：箭头换成小铅笔（笔尖对齐热点），小猫隐藏，原生插入符染主题色
 * 小猫是「伙伴」：紧贴指针右上（4~6px 间距），永不遮挡目标元素。性能同前：无 filter/backdrop-filter，
 * 静止 700ms 停 rAF，眨眼/甩尾交给 CSS。
 */
import { onBeforeUnmount, onMounted, ref } from "vue";

const enabled = ref(false);
const hovering = ref(false);
const pressing = ref(false);
const overText = ref(false);
const visible = ref(false);

const pointerRef = ref<HTMLElement | null>(null);
const mascotRef = ref<HTMLElement | null>(null);
const dotRef = ref<HTMLElement | null>(null);
const rippleRef = ref<HTMLElement | null>(null);
const trailRefs: (HTMLElement | null)[] = [];
const setTrailRef = (el: HTMLElement | null, i: number) => {
  trailRefs[i] = el;
};

/** 两段拖尾，仅在移动时按速度显现 */
const trail = [
  { size: 24, ease: 0.34 },
  { size: 15, ease: 0.18 }
];
const trailPos = trail.map(() => ({ x: -300, y: -300 }));

const INTERACTIVE = [
  "a",
  "button",
  "[role='button']",
  ".el-button",
  ".el-switch",
  ".el-checkbox",
  ".el-radio",
  ".el-tabs__item",
  ".el-dropdown",
  ".el-select",
  ".el-slider",
  ".el-pagination button",
  ".side-item",
  ".side-fold",
  ".layout-collapse",
  ".demo-btn",
  ".tool-btn",
  ".link-btn",
  ".tab-group button",
  ".cursor-pointer",
  "[cursor-pointer]"
].join(", ");

const TEXT_FIELDS = [
  "input[type='text']",
  "input[type='password']",
  "input[type='number']",
  "input[type='search']",
  "input:not([type])",
  "textarea",
  "[contenteditable='true']",
  ".el-textarea__inner"
].join(", ");

/** 指针图形的尖端在 22px 盒内的偏移（24 viewBox → 22px 缩放后） */
const ARROW_TIP = { x: (4.6 / 24) * 22, y: (2.6 / 24) * 22 };
const PEN_TIP = { x: (3.4 / 24) * 22, y: (20.6 / 24) * 22 };

let mouseX = -300;
let mouseY = -300;
let catX = -300;
let catY = -300;
let rafId = 0;
let running = false;
let idleSince = 0;
let lastTs = 0;
let lastCheck = 0;
let speed = 0;
let tiltX = 0;

const applyPosition = () => {
  const tip = overText.value ? PEN_TIP : ARROW_TIP;
  if (pointerRef.value) {
    pointerRef.value.style.transform = `translate3d(${mouseX - tip.x}px, ${mouseY - tip.y}px, 0) rotate(${tiltX * 0.5}deg)`;
  }
  if (dotRef.value) dotRef.value.style.transform = `translate3d(${mouseX}px, ${mouseY}px, 0) translate(-50%, -50%)`;
  // 小猫伙伴：贴在指针右上方，视觉底边离光标约 1px（SVG 底部有内边距，取正值补偿）
  catX += (mouseX - 4 - catX) * 0.62;
  catY += (mouseY + 3 - catY) * 0.62;
  if (mascotRef.value) {
    mascotRef.value.style.transform = `translate3d(${catX}px, ${catY}px, 0) translateY(-100%) rotate(${tiltX * 0.4}deg)`;
  }
};

const render = (ts: number) => {
  rafId = 0;
  const dt = lastTs ? Math.min(48, ts - lastTs) : 16;
  lastTs = ts;
  applyPosition();

  // 拖尾：只在有速度时可见
  let px = mouseX;
  let py = mouseY;
  let moving = false;
  for (let i = 0; i < trailPos.length; i++) {
    const pos = trailPos[i]!;
    pos.x += (px - pos.x) * (trail[i]!.ease * (dt / 16));
    pos.y += (py - pos.y) * (trail[i]!.ease * (dt / 16));
    const el = trailRefs[i];
    if (el) {
      el.style.transform = `translate3d(${pos.x}px, ${pos.y}px, 0) translate(-50%, -50%)`;
      el.style.opacity = String(Math.min(0.45, speed / 26) * (i === 0 ? 0.5 : 0.34));
      if (Math.abs(px - pos.x) + Math.abs(py - pos.y) > 0.4) moving = true;
    }
    px = pos.x;
    py = pos.y;
  }
  speed *= Math.exp(-dt / 90);
  tiltX *= Math.exp(-dt / 140);

  if (moving || speed > 0.6 || ts - idleSince < 700) {
    rafId = requestAnimationFrame(render);
  } else {
    running = false;
    lastTs = 0;
    trailRefs.forEach((el) => el && (el.style.opacity = "0"));
  }
};

const kick = () => {
  if (running) return;
  running = true;
  lastTs = 0;
  rafId = requestAnimationFrame(render);
};

const onPointerMove = (e: PointerEvent) => {
  const dx = e.clientX - mouseX;
  const dy = e.clientY - mouseY;
  mouseX = e.clientX;
  mouseY = e.clientY;

  if (!visible.value) {
    visible.value = true;
    catX = mouseX - 4;
    catY = mouseY + 3;
    trailPos.forEach((p) => {
      p.x = mouseX;
      p.y = mouseY;
    });
  }
  speed = Math.min(60, speed * 0.6 + Math.hypot(dx, dy) * 0.9);
  tiltX = Math.max(-9, Math.min(9, dx * 0.6));
  idleSince = performance.now();

  // 命中检测节流到 80ms：大选择器每次事件都跑 closest 会明显吃主线程
  const now = performance.now();
  if (now - lastCheck > 80) {
    lastCheck = now;
    const target = e.target as HTMLElement | null;
    if (target?.closest) {
      overText.value = !!target.closest(TEXT_FIELDS);
      hovering.value = !!target.closest(INTERACTIVE);
    }
  }
  kick();
};

const spawnRipple = (x: number, y: number) => {
  const el = rippleRef.value;
  if (!el) return;
  el.style.setProperty("--x", `${x}px`);
  el.style.setProperty("--y", `${y}px`);
  el.classList.remove("burst");
  void el.offsetWidth;
  el.classList.add("burst");
};

const onPointerDown = (e: PointerEvent) => {
  pressing.value = true;
  spawnRipple(e.clientX, e.clientY);
};
const onPointerUp = () => (pressing.value = false);
const onLeave = () => (visible.value = false);
const onEnter = () => (visible.value = true);

onMounted(() => {
  const fine = window.matchMedia("(pointer: fine)").matches;
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (!fine || reduced || "ontouchstart" in window) return;
  enabled.value = true;
  document.documentElement.classList.add("has-custom-cursor");
  window.addEventListener("pointermove", onPointerMove, { passive: true });
  window.addEventListener("pointerdown", onPointerDown, { passive: true });
  window.addEventListener("pointerup", onPointerUp, { passive: true });
  document.documentElement.addEventListener("pointerleave", onLeave);
  document.documentElement.addEventListener("pointerenter", onEnter);
});

onBeforeUnmount(() => {
  cancelAnimationFrame(rafId);
  window.removeEventListener("pointermove", onPointerMove);
  window.removeEventListener("pointerdown", onPointerDown);
  window.removeEventListener("pointerup", onPointerUp);
  document.documentElement.removeEventListener("pointerleave", onLeave);
  document.documentElement.removeEventListener("pointerenter", onEnter);
  document.documentElement.classList.remove("has-custom-cursor");
});
</script>

<style lang="scss">
html.has-custom-cursor,
html.has-custom-cursor * {
  cursor: none !important;
}
/* 文本区：指针由铅笔接管，原生插入符染主题色 */
html.has-custom-cursor input,
html.has-custom-cursor textarea,
html.has-custom-cursor select,
html.has-custom-cursor [contenteditable="true"] {
  cursor: none !important;
  caret-color: var(--el-color-primary, #12b886);
}

.custom-cursor-layer {
  position: fixed;
  inset: 0;
  z-index: 99999;
  pointer-events: none;
  --cc: var(--el-color-primary, #12b886);
  --cc-ink: #2a2521;
}

/* ---------- 精确指针 ---------- */
.cc-pointer {
  position: fixed;
  top: 0;
  left: 0;
  width: 22px;
  height: 22px;
  will-change: transform;
  filter: drop-shadow(0 1.5px 2.5px rgba(16, 24, 40, 0.45));
  transition: opacity 0.12s ease;
}
.cc-pointer.hidden {
  opacity: 0;
}
.cc-arrow,
.cc-pen {
  display: block;
  width: 100%;
  height: 100%;
  overflow: visible;
}
.cc-pen {
  display: none;
}
.cc-arrow-fill {
  fill: #ffffff;
  stroke: var(--cc-ink);
  stroke-width: 1.7;
  stroke-linejoin: round;
  transition: fill 0.14s ease;
}
.custom-cursor-layer:not(.text) .cc-pointer.hovering .cc-arrow-fill {
  fill: color-mix(in srgb, var(--cc) 38%, #fff);
}
.custom-cursor-layer.text .cc-arrow {
  display: none;
}
.custom-cursor-layer.text .cc-pen {
  display: block;
}
.cc-pointer.pressing .cc-arrow,
.cc-pointer.pressing .cc-pen {
  transform: scale(0.82);
  transform-origin: 18% 12%;
}

/* ---------- 热点环 ---------- */
.cc-hotspot {
  position: fixed;
  top: 0;
  left: 0;
  width: 11px;
  height: 11px;
  border-radius: 50%;
  background: color-mix(in srgb, var(--cc) 82%, #fff);
  border: 2px solid rgba(255, 255, 255, 0.95);
  box-shadow: 0 0 0 1.2px rgba(22, 28, 45, 0.35), 0 1px 4px rgba(16, 24, 40, 0.3);
  will-change: transform;
  transition: opacity 0.16s ease, background-color 0.14s ease;
  /* 平时完全隐形：小蓝点会叠在箭头尖端造成遮挡；
     进入可点元素时才现身脉冲一次，提示语义保留 */
  opacity: 0;
}
.cc-hotspot.hidden {
  opacity: 0;
}
.cc-hotspot.hovering {
  opacity: 1;
  animation: cc-hotspot-pulse 0.45s ease-out;
}
@keyframes cc-hotspot-pulse {
  0% {
    box-shadow: 0 0 0 1.2px rgba(22, 28, 45, 0.35), 0 0 0 0 color-mix(in srgb, var(--cc) 55%, transparent);
  }
  100% {
    box-shadow: 0 0 0 1.2px rgba(22, 28, 45, 0.35), 0 0 0 12px transparent;
  }
}

/* ---------- 小猫伙伴 ---------- */
.cc-mascot {
  position: fixed;
  top: 0;
  left: 0;
  width: 44px;
  height: 44px;
  will-change: transform;
  transition: opacity 0.12s ease;
  opacity: 0.96;
}
.cc-mascot.hidden {
  opacity: 0;
}
.cc-cat {
  display: block;
  width: 100%;
  height: 100%;
  overflow: visible;
  transition: transform 0.18s cubic-bezier(0.3, 1.5, 0.5, 1);
  transform-origin: 30% 92%;
}
.cc-mascot.hovering > .cc-cat {
  transform: scale(1.09) translateY(-1px);
}
.cc-mascot.pressing > .cc-cat {
  transform: scale(0.85, 0.78) translateY(2px);
  transition-duration: 0.08s;
}

.cc-shadow {
  fill: rgba(16, 24, 40, 0.16);
}
/* 头：logo 1:1 轮廓，蜡笔风粗炭描边（粗细按 logo 比例 ≈ 头宽 5.5%） */
.cc-head {
  fill: #fffdf9;
  stroke: #2a2521;
  stroke-width: 2.3;
  stroke-linejoin: round;
  stroke-linecap: round;
}
.cc-ear-in {
  fill: #f5c1bd;
  opacity: 0.92;
}
.cc-tail-line {
  fill: none;
  stroke: #2a2521;
  stroke-width: 5.6;
  stroke-linecap: round;
}
.cc-tail-fill {
  fill: none;
  stroke: #fffdf9;
  stroke-width: 2.6;
  stroke-linecap: round;
}
/* 竖举的书（书脊朝屏）+ 书腰条 + 竖排书名 */
.cc-book {
  fill: #2e4066;
  stroke: #2a2521;
  stroke-width: 2.2;
  stroke-linejoin: round;
}
.cc-spine {
  fill: #ece6d6;
  stroke: #2a2521;
  stroke-width: 0.9;
}
.cc-book-text {
  fill: #3d4654;
  font-size: 2.9px;
  font-family: "Songti SC", "SimSun", serif;
  font-weight: 600;
}
.cc-clasp {
  fill: #e3c27e;
  stroke: #2a2521;
  stroke-width: 0.7;
}
.cc-paw {
  fill: #fffdf9;
  stroke: #2a2521;
  stroke-width: 2.2;
}
.cc-grass {
  fill: #7fa055;
}
.cc-blush {
  fill: #f8c4c4;
  opacity: 0.8;
}
.cc-eye {
  fill: #2a2521;
}

.cc-eyes {
  transform-box: fill-box;
  transform-origin: center;
  animation: cc-blink 4.6s infinite;
}
@keyframes cc-blink {
  0%,
  92%,
  100% {
    transform: scaleY(1);
  }
  95%,
  97% {
    transform: scaleY(0.12);
  }
}

.cc-happy {
  fill: none;
  stroke: #2a2521;
  stroke-width: 2.1;
  stroke-linecap: round;
  opacity: 0;
  transition: opacity 0.12s ease;
}
.cc-mascot.hovering .cc-eyes {
  opacity: 0;
}
.cc-mascot.hovering .cc-happy {
  opacity: 1;
}
.cc-mascot.hovering .cc-grass {
  transform: rotate(-6deg);
  transform-origin: 60% 50%;
  transition: transform 0.2s ease;
}

.cc-tail {
  transform-box: fill-box;
  transform-origin: 8% 30%;
  animation: cc-tail 2.6s ease-in-out infinite;
}
@keyframes cc-tail {
  0%,
  100% {
    transform: rotate(-5deg);
  }
  50% {
    transform: rotate(9deg);
  }
}
.cc-mascot.hovering .cc-tail {
  animation-duration: 0.9s;
}

/* ---------- 拖尾（速度显影，静止为 0） ---------- */
.cc-trail {
  position: fixed;
  top: 0;
  left: 0;
  border-radius: 50%;
  background: radial-gradient(circle, color-mix(in srgb, var(--cc) 42%, transparent) 0%, transparent 70%);
  opacity: 0;
  will-change: transform, opacity;
  pointer-events: none;
}

/* ---------- 点击波纹 ---------- */
.cc-ripple {
  position: fixed;
  top: 0;
  left: 0;
  width: 40px;
  height: 40px;
  border-radius: 50%;
  border: 2px solid color-mix(in srgb, var(--cc) 70%, transparent);
  opacity: 0;
  pointer-events: none;
}
.cc-ripple.burst {
  animation: cc-burst 0.5s cubic-bezier(0.2, 0.7, 0.3, 1) forwards;
}
@keyframes cc-burst {
  0% {
    opacity: 0.8;
    transform: translate3d(var(--x, 0), var(--y, 0), 0) translate(-50%, -50%) scale(0.35);
  }
  100% {
    opacity: 0;
    transform: translate3d(var(--x, 0), var(--y, 0), 0) translate(-50%, -50%) scale(2.1);
  }
}

@media print {
  .custom-cursor-layer {
    display: none;
  }
}
</style>
