import { computed, nextTick, onBeforeUnmount, ref, watch, type Ref } from "vue";
import { useRoute } from "vue-router";
import useGlobalStore from "@/stores/modules/global.ts";
import { useSiteStore } from "@/stores/modules/site.ts";
import { createGlassSystem, type GlassSystem } from "@/lens/index.js";
// lens 样式必须在此全局引入（此前只挂在登录页 chunk，其他页面 canvas 无定位样式会把布局顶下去）
import "@/lens/tokens.css";
import "@/lens/components.css";

/** 参与折射的表面候选：article/section 语义卡片 + 各类 *-card / *-panel / 页头与条带容器。
    注意用 [class*=] 而非 [class$=]：多 class 元素（如 "me-card main"）用结尾匹配会全部失效。 */
const INCLUDE =
  "article, section, .el-card, [class*='-card'], [class*='-panel'], [class*='-strip'], .resume-detail, .cs-chat, .as-section";
/** 排除：密集数据、表单控件、布局骨架（这些用 CSS 玻璃或保持原样，避免影响可读性与性能）。
    .news-card-body：news-card 的内层包裹，两层玻璃叠加会双重雾化发白，只保留外层；
    .pc-block：学生档案卡内的技能标签/职业测评/简历概览小块，单独折射会让内容看起来错位溢出，
    外层 profile-card 已整体折射，内部保持 CSS 材质 */
const EXCLUDE =
  ".el-table, .el-dialog, .el-drawer, .el-popper, .el-message-box, .el-overlay, .el-input, .el-select, input, textarea, button, .layout-header, .layout-aside, .side-nav, .side-item, .demo-card, .card-title, .card-head, .card-tip, .gaps-card, .news-card-body, .pc-block";
/** 每屏最多折射表面数：每个表面一次裁剪 blit，过多会掉帧 */
const MAX_SURFACES = 32;

/** 首屏渲染完再初始化 WebGL：编译着色器 + 建 FBO 是同步阻塞的，抢在首屏前会明显发白/卡顿 */
const whenIdle = (fn: () => void, timeout = 900) => {
  const ric = (window as unknown as { requestIdleCallback?: (cb: () => void, o?: { timeout: number }) => number }).requestIdleCallback;
  if (ric) ric(fn, { timeout });
  else window.setTimeout(fn, 260);
};

type StageEl = HTMLElement & { $el?: HTMLElement };

/**
 * 页面级液态玻璃舞台：把布局根节点当作 lens stage，
 * canvas 垫在内容下方折射模糊风景，页面面板自动挂 data-glass 成为玻璃表面。
 */
export function usePageLens(stageRef: Ref<HTMLElement | null>) {
  const globalStore = useGlobalStore();
  const siteStore = useSiteStore();
  void siteStore.fetch();
  const route = useRoute();
  const lensReady = ref(false);

  /** 实际生效的壁纸地址：用户自选 > 主界面分配 > 站点默认 > 内置默认 */
  const wallSrc = computed(() =>
    siteStore.wallpaperSrcOf(globalStore.wallpaperPick || siteStore.wallpaperMain || siteStore.wallpaperDefault)
  );

  let system: GlassSystem | null = null;
  let observer: MutationObserver | null = null;
  let classObserver: MutationObserver | null = null;
  let scanTimer = 0;
  let followTimer = 0;
  let rafId = 0;
  let img: HTMLImageElement | null = null;

  const stageEl = (): HTMLElement | null => {
    const raw = stageRef.value as StageEl | null;
    if (!raw) return null;
    return ((raw as StageEl).$el ?? raw) as HTMLElement;
  };

  const loadImage = (src: string) =>
    new Promise<HTMLImageElement>((resolve) => {
      const el = new Image();
      el.onload = () => resolve(el);
      el.onerror = () => resolve(el);
      el.src = src;
    });

  /**
   * 预模糊缓存（仅当用户把「背景清晰度」调模糊时才走这条路）：
   * 在 1/3 分辨率下模糊再放大，像素量少约 9 倍，避免整屏 filter:blur 阻塞主线程。
   * 默认 0 = 完全清晰 —— 与登录页一致：折射要有细节可折，背景一糊玻璃就退化成灰白磨砂。
   */
  let blurCanvas: HTMLCanvasElement | null = null;
  let blurKey = "";
  const blurredScenery = (vw: number, vh: number, blur: number, sx: number, sy: number, sw: number, sh: number) => {
    if (blur <= 0) return null;
    const key = `${wallSrc.value}|${vw}|${vh}|${blur}|${Math.round(sx)}|${Math.round(sy)}|${Math.round(sw)}|${Math.round(sh)}`;
    if (blurCanvas && blurKey === key) return blurCanvas;
    const k = 0.34;
    const c = document.createElement("canvas");
    c.width = Math.max(1, Math.round(vw * k));
    c.height = Math.max(1, Math.round(vh * k));
    const g = c.getContext("2d");
    if (!g || !img) return null;
    g.filter = `blur(${Math.max(0.4, blur * k)}px)`;
    g.drawImage(img, sx * k, sy * k, sw * k, sh * k);
    blurCanvas = c;
    blurKey = key;
    return c;
  };

  /** 采样画布内容：与登录页同款配方 —— 清晰壁纸按 cover 对齐 + 底部渐变遮罩，无白纱 */
  const artwork = (ctx: CanvasRenderingContext2D, info: { width: number; height: number }) => {
    const { width, height } = info;
    const el = stageEl();
    if (!el) return;
    const rect = el.getBoundingClientRect();
    if (!rect.width || !rect.height) return;
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const dark = document.documentElement.classList.contains("dark");
    const k = width / rect.width;
    ctx.save();
    ctx.scale(k, k);
    ctx.translate(-rect.left, -rect.top);
    ctx.fillStyle = dark ? "#0b0f14" : "#e6f0e8";
    ctx.fillRect(0, 0, vw, vh);
    if (img?.naturalWidth) {
      // 与登录页 makeArtwork 完全一致的 cover 对齐（不再放大 1.08，保证画布内外像素对齐）
      const scale = Math.max(vw / img.naturalWidth, vh / img.naturalHeight);
      const dw = img.naturalWidth * scale;
      const dh = img.naturalHeight * scale;
      const dx = (vw - dw) / 2;
      const dy = (vh - dh) / 2;
      const blurred = blurredScenery(vw, vh, globalStore.glassTuning.backgroundBlur, dx, dy, dw, dh);
      if (blurred) {
        ctx.drawImage(blurred, 0, 0, vw, vh);
      } else {
        ctx.drawImage(img, dx, dy, dw, dh);
      }
    }
    // 复刻登录页 .scenery-shade：亮色只有底部渐变，暗色叠一层暗纱 —— 画布内外色调一致才不会显出色带。
    // 不叠白纱：白纱会把折射冲淡成磨砂（登录页通透的关键就是背景保持鲜艳）
    if (dark) {
      ctx.fillStyle = "rgba(4, 6, 10, 0.32)";
      ctx.fillRect(0, 0, vw, vh);
    }
    const fade = dark ? 0.22 : 0.2;
    const alpha = dark ? 0.55 : 0.32;
    const g = ctx.createLinearGradient(0, vh, 0, vh * (1 - fade));
    g.addColorStop(0, `rgba(0, 0, 0, ${alpha})`);
    g.addColorStop(1, "rgba(0, 0, 0, 0)");
    ctx.fillStyle = g;
    ctx.fillRect(0, vh * (1 - fade), vw, vh * fade);
    ctx.restore();
  };

  const clearMarks = () => {
    stageEl()?.querySelectorAll<HTMLElement>("[data-lens-owned], [data-lens-support]").forEach((el) => {
      delete el.dataset.glass;
      delete el.dataset.lensOwned;
      delete el.dataset.lensSupport;
      el.classList.remove("lens-surface");
      // 撤销 inline 清底（见 scan），还原组件自己的玻璃样式
      ["backdrop-filter", "-webkit-backdrop-filter", "background", "background-color", "background-image", "border-color", "box-shadow"].forEach(
        (p) => el.style.removeProperty(p)
      );
    });
  };

  /**
   * 把元素自身的底色/边框/阴影清空，完全交给 canvas 上的折射材质呈现。
   * 全透明是有意的：卡片的「面」由 lens 着色器绘制（折射 + 高光 + 边缘），
   * DOM 再叠一层白纱会盖掉折射，玻璃就变回磨砂塑料。
   */
  const clearSurfaceStyles = (node: HTMLElement) => {
    node.style.setProperty("background", "transparent", "important");
    node.style.setProperty("background-color", "transparent", "important");
    node.style.setProperty("background-image", "none", "important");
    node.style.setProperty("border-color", "transparent", "important");
    node.style.setProperty("box-shadow", "none", "important");
    node.style.setProperty("backdrop-filter", "none", "important");
    node.style.setProperty("-webkit-backdrop-filter", "none", "important");
  };

  let lastChosen: HTMLElement[] = [];

  /** 扫描当前页面，挑出面积足够大的可见面板/卡片作为玻璃表面 */
  const scan = () => {
    const el = stageEl();
    if (!el || !system || document.hidden) return;
    const stageRect = el.getBoundingClientRect();
    const maxArea = stageRect.width * stageRect.height * 0.82; // 整页包裹层不当玻璃
    const webglReady = !!el.classList.contains("webgl-ready");

    // 不按视口过滤：首屏之下的卡片也要标记，否则往下滚动会露出未清底的白卡片
    const candidates = [...el.querySelectorAll<HTMLElement>(INCLUDE)]
      .filter((node) => !node.closest(EXCLUDE) && node.getClientRects().length)
      .map((node) => ({ node, r: node.getBoundingClientRect() }))
      .filter(({ r }) => r.width > 180 && r.height > 56 && r.width * r.height < maxArea);

    // 全部候选都标记（大块先画、小块后叠，renderer 按深度排序绘制）；
    // 只有超出数量上限的候选才不标记，它们的祖先仍会被清底，不会挡住内层玻璃
    const chosen = candidates.sort((a, b) => b.r.width * b.r.height - a.r.width * a.r.height).slice(0, MAX_SURFACES);
    const nodes = chosen.map((c) => c.node);

    // 表面集合没变就不重写样式（clearMarks + 清底会触发整页样式重算，是切页卡顿的来源之一）
    if (lastChosen.length === nodes.length && nodes.every((n) => lastChosen.includes(n))) {
      syncGeometry();
      return;
    }

    clearMarks();
    lastChosen = nodes;

    // 按面积从大到小标记（大块先画，小块后叠加，符合玻璃层叠直觉）
    chosen.forEach(({ node, r }) => {
        node.dataset.glass = r.width * r.height > 70000 ? "panel" : "small";
        node.dataset.lensOwned = "1";
        node.classList.add("lens-surface");
        if (webglReady) clearSurfaceStyles(node);
      });

    if (webglReady) {
      const chosenNodes = new Set(chosen.map((c) => c.node));
      // 被数量上限截掉的外层候选：自己不作玻璃，但必须清底，否则会挡住内层卡片玻璃
      chosen.forEach(({ node }) => {
        for (let p = node.parentElement; p && p !== el; p = p.parentElement) {
          if (chosenNodes.has(p) || p.dataset.lensSupport || !p.matches(INCLUDE) || p.closest(EXCLUDE)) continue;
          p.dataset.lensSupport = "1";
          clearSurfaceStyles(p);
        }
      });
    }
    // renderer 没有 DOM 事件入口，标记后必须显式触发几何重算，否则折射永远不会绘制
    system?.renderer?.invalidate(240);
  };

  /** 滚动/尺寸变化时同步几何（rAF 节流） */
  const syncGeometry = () => {
    if (rafId) return;
    rafId = requestAnimationFrame(() => {
      rafId = 0;
      system?.renderer?.invalidate();
    });
  };

  /**
   * 扫描调度。urgent=true 走 rAF 双帧（页面切换、数据渲染完成后必须立刻跟上，
   * 否则玻璃有约 1s 空窗）；false 走空闲帧（首屏等重活让路）。
   */
  const scheduleScan = (delay = 400, urgent = false) => {
    window.clearTimeout(scanTimer);
    window.clearTimeout(followTimer);
    scanTimer = window.setTimeout(() => {
      if (urgent) {
        // 等两帧确保新页面 DOM 与样式就绪，再测量标记
        requestAnimationFrame(() => requestAnimationFrame(() => {
          scan();
          syncGeometry();
        }));
      } else {
        // 扫描要遍历并测量全部候选元素，放到空闲帧执行，避免路由切换时和首屏抢主线程
        whenIdle(() => {
          scan();
          syncGeometry();
        }, 400);
      }
    }, delay);
  };

  const onScroll = () => syncGeometry();
  const onResize = () => scheduleScan(200, true);

  const mount = async () => {
    await nextTick();
    const el = stageEl();
    if (!el || system) return;
    // 站点壁纸分配异步拉取：等一次 fetch，否则首帧会用错图
    await siteStore.fetch();
    const image = await loadImage(wallSrc.value);
    img = image;
    if (!image.naturalWidth || system || !globalStore.glassMode) return;
    // 让首屏先出像素，再在空闲时构建 GPU 管线
    await new Promise<void>((resolve) => whenIdle(() => resolve()));
    if (system || !globalStore.glassMode || !stageEl()) return;
    try {
      system = createGlassSystem(el, {
        scene: "aurora",
        // 材质由 store 的 glassTuning 驱动（可在玻璃开关的调节面板里实时调整）
        material: { ...globalStore.glassTuning },
        motion: false,
        // 与登录页一致：边缘光 / 高光跟随鼠标（renderer 内部 50ms 节流，只更新一个 uniform，
        // 不做逐帧几何读取 —— liveGeometry 仍关闭，鼠标移动不会触发 reflow）
        pointerReactive: true,
        liveGeometry: false,
        artwork
      });
    } catch {
      system = null;
      return;
    }
    // 布局根节点不适合套 lens 的全局 reset（按钮边框、文字色），换成自有类；
    // webgl-ready / fallback 类保留，渲染与降级判断依赖它们
    el.classList.remove("lg-stage");
    el.classList.add("app-lens-stage");
    system.renderer?.set({ brightness: 1 });
    // webgl-ready 由渲染器在 GPU 真正就绪后异步添加，用属性观察镜像到 lensReady
    const syncReady = () => {
      lensReady.value = el.classList.contains("webgl-ready");
      // GPU 真正就绪后立刻扫一次：清底 + 标记必须马上做，否则首屏玻璃有空窗
      if (lensReady.value) scheduleScan(60, true);
    };
    syncReady();
    classObserver = new MutationObserver(syncReady);
    classObserver.observe(el, { attributes: true, attributeFilter: ["class"] });

    el.addEventListener("scroll", onScroll, { capture: true, passive: true });
    window.addEventListener("resize", onResize);
    // 只有新增/移除「可能的玻璃元素」才重扫；表格滚动、聊天打字这类文本变化不该触发整页重测
    observer = new MutationObserver((records) => {
      for (const rec of records) {
        if (rec.type !== "childList") continue;
        for (const node of rec.addedNodes) {
          if (node.nodeType !== 1) continue;
          const el2 = node as HTMLElement;
          if (el2.matches?.(INCLUDE) || el2.querySelector?.(INCLUDE)) {
            scheduleScan(140, true);
            return;
          }
        }
      }
    });
    observer.observe(el, { childList: true, subtree: true });
    scheduleScan(300);
  };

  const unmount = () => {
    window.clearTimeout(scanTimer);
    window.clearTimeout(followTimer);
    if (rafId) cancelAnimationFrame(rafId);
    rafId = 0;
    observer?.disconnect();
    observer = null;
    classObserver?.disconnect();
    classObserver = null;
    const el = stageEl();
    el?.removeEventListener("scroll", onScroll, true);
    window.removeEventListener("resize", onResize);
    clearMarks();
    lastChosen = [];
    system?.destroy();
    system = null;
    // destroy 内部 suspendGPU 会重新挂 fallback 类，类清理必须放在其后
    el?.classList.remove("app-lens-stage", "webgl-ready", "fallback", "lg-stage");
    lensReady.value = false;
  };

  watch(
    () => globalStore.glassMode,
    (on) => (on ? mount() : unmount()),
    { immediate: true }
  );

  // 壁纸切换：重载贴图并让预模糊缓存失效；布局背景由 --app-wallpaper CSS 变量自动跟随。
  // 监听解析后的地址（而不是用户自选 id），管理端改分配 / 删除上传壁纸也能即时生效。
  watch(wallSrc, async (src) => {
    const image = await loadImage(src);
    if (image.naturalWidth) img = image;
    blurCanvas = null;
    blurKey = "";
    system?.renderer?.invalidate(60);
    system?.setScene("aurora");
  });

  // 路由切换后页面内容重建：先扫一次（表面集合未变时走快路径，几乎零成本），
  // 再兜底扫一次接住异步数据渲染出的卡片 —— 两条路都是急速帧，消除切页后的折射空窗
  watch(
    () => route.path,
    () => {
      scheduleScan(140, true);
      window.clearTimeout(followTimer);
      followTimer = window.setTimeout(() => {
        scan();
        syncGeometry();
      }, 640);
    }
  );

  // 调节面板：折射/雾度/色散/高光/色散实时生效，背景清晰度变化需要重绘采样画布
  watch(
    () => ({ ...globalStore.glassTuning }),
    (next, prev) => {
      if (!system) return;
      system.setMaterial({
        refraction: next.refraction,
        blur: next.blur,
        dispersion: next.dispersion,
        specular: next.specular,
        warmth: next.warmth
      });
      if (prev && next.backgroundBlur !== prev.backgroundBlur) {
        window.setTimeout(() => system?.setScene("aurora"), 40);
      }
    },
    { deep: true }
  );

  // 暗色切换后重绘采样画布
  watch(
    () => globalStore.isDark,
    () => window.setTimeout(() => system?.setScene("aurora"), 60)
  );

  onBeforeUnmount(unmount);

  return { lensReady };
}
