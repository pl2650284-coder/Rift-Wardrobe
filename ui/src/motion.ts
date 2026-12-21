/**
 * transitions.dev motion orchestrator engineered for vanilla innerHTML renders.
 *
 * Key guarantees:
 * 1. rAF two-step placement so newly created sliding pills (tabs & sidebar rail)
 *    and trend chart bars ALWAYS transition in Chromium / WebView2.
 * 2. Animation continuity (negative animation-delay) so async IPC re-renders
 *    occurring 15-80ms after opening a drawer, modal, or route NEVER abort the
 *    running entrance animation.
 * 3. Async-aware switch bounce: fires only once the checkbox actually reflects
 *    the user's target checked state (handles async IPC saves cleanly).
 */

type RectBox = { left: number; top: number; width: number; height: number };

type TabGroupSnapshot = {
  activeIndex: number;
  rect: RectBox;
};

type ActiveSlideMemory = {
  from: RectBox;
  to: RectBox;
  startedAt: number;
};

type PendingSwitchState = {
  selector: string;
  targetChecked: boolean;
  startedAt: number | null;
  createdAt: number;
};

export type MotionBeforeSnapshot = {
  tabGroups: Map<string, TabGroupSnapshot>;
  railActive: TabGroupSnapshot | null;
  hasModal: boolean;
  hasHexModal: boolean;
  hasDrawer: boolean;
  viewKey: string;
  trendBarHeights: string[];
  flipTops: Map<string, number>;
};

export type MotionAfterContext = {
  viewKey: string;
  viewDirection?: "forward" | "back" | "neutral";
  isFirstRender: boolean;
};

const PILL_GROUP_SELECTOR = ".mp-seg, .segmented, .theme-choice, .news-mode-tabs, .comp-filters, .as-pos-tabs";
const BAR_GROUP_SELECTOR = ".companion-tabs, .news-tabs, .hex-detail-tabs";
const ACTIVE_TAB_SELECTOR = ".is-active, .segment--active, .theme-option--active, .news-mode-tab--active, .news-tab--active";

let pendingSwitch: PendingSwitchState | null = null;
let pendingFavoriteId: number | null = null;
let pendingFlipSort = false;
let closingOverlay = false;

// Continuity timestamps so async re-renders mid-animation never cut motion short.
let activeModalEnterAt = 0;
let activeHexModalEnterAt = 0;
let activeSheetEnterAt = 0;
let activeViewEnter: { viewKey: string; dir: "forward" | "back" | "neutral"; startedAt: number } | null = null;
const activeTabSlides = new Map<string, ActiveSlideMemory>();
let activeRailSlide: ActiveSlideMemory | null = null;

function nowPerf(): number {
  return typeof performance !== "undefined" ? performance.now() : Date.now();
}

/** Parse CSS duration custom property safely even after minification (.3s vs 300ms). */
export function cssMs(name: string, fallback: number): number {
  if (typeof getComputedStyle !== "function" || !document?.documentElement) return fallback;
  const raw = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  if (!raw) return fallback;
  const num = parseFloat(raw);
  if (Number.isNaN(num)) return fallback;
  return raw.endsWith("ms") ? num : num * 1000;
}

export function isMotionReduced(root: HTMLElement): boolean {
  if (root.dataset.motion === "false") return true;
  return window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
}

/** Mark a switch interaction; plays once the DOM actually reflects `targetChecked`. */
export function markSwitchToggled(selector: string, targetChecked?: boolean): void {
  pendingSwitch = {
    selector,
    targetChecked: targetChecked ?? true,
    startedAt: null,
    createdAt: nowPerf(),
  };
}

/** Mark a skin ID so only the just-favorited heart pops (never on un-favorite or mount). */
export function markFavoriteActivated(skinId: number): void {
  pendingFavoriteId = skinId;
}

/** Request FLIP reorder on the next render (for sortable tables). */
export function markTableSortPending(): void {
  pendingFlipSort = true;
}

function groupKey(el: HTMLElement, index: number): string {
  const label = el.getAttribute("aria-label");
  if (label) return `${el.className.split(" ")[0]}:${label}`;
  const firstBtn = el.querySelector<HTMLElement>("button");
  if (firstBtn) {
    const attr = [...firstBtn.attributes].find((a) => a.name.startsWith("data-"));
    if (attr) return `${el.className.split(" ")[0]}:${attr.name}`;
  }
  return `${el.className.split(" ")[0]}#${index}`;
}

function readRelativeBox(container: HTMLElement, el: HTMLElement): RectBox {
  const c = container.getBoundingClientRect();
  const r = el.getBoundingClientRect();
  const cs = typeof getComputedStyle === "function" ? getComputedStyle(container) : null;
  const bl = cs ? parseFloat(cs.borderLeftWidth) || 0 : 0;
  const bt = cs ? parseFloat(cs.borderTopWidth) || 0 : 0;
  return {
    left: Math.round((r.left - c.left - bl) * 100) / 100,
    top: Math.round((r.top - c.top - bt) * 100) / 100,
    width: Math.round(r.width * 100) / 100,
    height: Math.round(r.height * 100) / 100,
  };
}

function readTabGroupBox(group: HTMLElement): TabGroupSnapshot | null {
  const buttons = [...group.querySelectorAll<HTMLElement>(":scope > button")];
  const activeIndex = buttons.findIndex((b) => b.matches(ACTIVE_TAB_SELECTOR));
  if (activeIndex < 0) return null;
  return {
    activeIndex,
    rect: readRelativeBox(group, buttons[activeIndex]),
  };
}

function readRailActiveBox(root: HTMLElement): TabGroupSnapshot | null {
  const nav = root.querySelector<HTMLElement>(".sidebar nav.sidebar-section");
  if (!nav) return null;
  const items = [...nav.querySelectorAll<HTMLElement>(":scope > .nav-item")];
  const activeIndex = items.findIndex((el) => el.classList.contains("nav-item--active"));
  if (activeIndex < 0) return null;
  return {
    activeIndex,
    rect: readRelativeBox(nav, items[activeIndex]),
  };
}

/** Capture geometry & overlay presence right before app.innerHTML is replaced. */
export function captureBeforeRender(root: HTMLElement, currentViewKey: string): MotionBeforeSnapshot {
  const tabGroups = new Map<string, TabGroupSnapshot>();
  let idx = 0;
  root.querySelectorAll<HTMLElement>(`${PILL_GROUP_SELECTOR}, ${BAR_GROUP_SELECTOR}`).forEach((group) => {
    const snap = readTabGroupBox(group);
    if (snap) tabGroups.set(groupKey(group, idx), snap);
    idx += 1;
  });

  const trendBarHeights: string[] = [];
  root.querySelectorAll<HTMLElement>(".mp-day-bar").forEach((bar) => {
    trendBarHeights.push(bar.style.height || "0%");
  });

  const flipTops = new Map<string, number>();
  if (pendingFlipSort) {
    const rows = [...root.querySelectorAll<HTMLElement>("[data-flip-key]")];
    if (rows.length > 0 && rows.length <= 50) {
      for (const row of rows) {
        const key = row.dataset.flipKey;
        if (key) flipTops.set(key, row.getBoundingClientRect().top);
      }
    }
  }

  return {
    tabGroups,
    railActive: readRailActiveBox(root),
    hasModal: Boolean(root.querySelector(".modal-backdrop")),
    hasHexModal: Boolean(root.querySelector(".detail-backdrop.hex-backdrop")),
    hasDrawer: Boolean(root.querySelector(".detail-backdrop:not(.hex-backdrop)")),
    viewKey: currentViewKey,
    trendBarHeights,
    flipTops,
  };
}

function applyBoxStyle(el: HTMLElement, rect: RectBox, radius?: string): void {
  el.style.width = `${rect.width}px`;
  el.style.height = `${rect.height}px`;
  if (radius) el.style.borderRadius = radius;
  el.style.transform = `translate3d(${rect.left}px, ${rect.top}px, 0)`;
}

function applyBarStyle(el: HTMLElement, rect: RectBox): void {
  el.style.width = `${rect.width}px`;
  el.style.transform = `translate3d(${rect.left}px, 0, 0)`;
}

function lerpBox(a: RectBox, b: RectBox, t: number): RectBox {
  const c = Math.max(0, Math.min(1, t));
  return {
    left: a.left + (b.left - a.left) * c,
    top: a.top + (b.top - a.top) * c,
    width: a.width + (b.width - a.width) * c,
    height: a.height + (b.height - a.height) * c,
  };
}

/**
 * Guarantee Chromium / WebView2 transitions a freshly inserted indicator element:
 * paint at `from` with `transition: none`, then on the next animation frame
 * enable transitions and move to `to`.
 */
function slideIndicator(
  el: HTMLElement,
  from: RectBox,
  to: RectBox,
  isBar: boolean,
  radius?: string,
  remainingMs?: number,
): void {
  el.style.transition = "none";
  if (isBar) applyBarStyle(el, from);
  else applyBoxStyle(el, from, radius);
  void el.offsetWidth;

  const trigger = () => {
    if (!el.isConnected) return;
    el.style.transition = "";
    if (remainingMs !== undefined && remainingMs > 0) {
      el.style.transitionDuration = `${Math.round(remainingMs)}ms`;
    }
    if (isBar) applyBarStyle(el, to);
    else applyBoxStyle(el, to, radius);
  };

  if (typeof requestAnimationFrame === "function") {
    requestAnimationFrame(trigger);
  } else {
    trigger();
  }
}

/** Snap all sliding pills/bars cleanly without transition (used on window resize). */
export function snapTabIndicators(root: HTMLElement): void {
  const railNav = root.querySelector<HTMLElement>(".sidebar nav.sidebar-section");
  if (railNav) {
    const railPill = railNav.querySelector<HTMLElement>(":scope > .t-rail-pill");
    const activeNav = railNav.querySelector<HTMLElement>(":scope > .nav-item--active");
    if (railPill && activeNav) {
      railPill.style.transition = "none";
      applyBoxStyle(railPill, readRelativeBox(railNav, activeNav), "9px");
      void railPill.offsetWidth;
      railPill.style.transition = "";
    }
  }

  root.querySelectorAll<HTMLElement>(PILL_GROUP_SELECTOR).forEach((group) => {
    const pill = group.querySelector<HTMLElement>(":scope > .t-tabs-pill");
    const active = group.querySelector<HTMLElement>(`:scope > button:is(${ACTIVE_TAB_SELECTOR})`);
    if (!pill || !active) return;
    const radius = getComputedStyle(active).borderRadius || "6px";
    pill.style.transition = "none";
    applyBoxStyle(pill, readRelativeBox(group, active), radius);
    void pill.offsetWidth;
    pill.style.transition = "";
  });

  root.querySelectorAll<HTMLElement>(BAR_GROUP_SELECTOR).forEach((group) => {
    const bar = group.querySelector<HTMLElement>(":scope > .t-tabs-bar-indicator");
    const active = group.querySelector<HTMLElement>(`:scope > button:is(${ACTIVE_TAB_SELECTOR})`);
    if (!bar || !active) return;
    bar.style.transition = "none";
    applyBarStyle(bar, readRelativeBox(group, active));
    void bar.offsetWidth;
    bar.style.transition = "";
  });
}

function hydrateSidebarRail(root: HTMLElement, before: MotionBeforeSnapshot, reduced: boolean): void {
  if (typeof document?.createElement !== "function") return;
  const nav = root.querySelector<HTMLElement>(".sidebar nav.sidebar-section");
  if (!nav) return;
  const next = readRailActiveBox(root);
  if (!next || next.rect.width <= 0 || next.rect.height <= 0) return;

  nav.classList.add("t-rail-ready");
  const pill = document.createElement("span");
  pill.className = "t-rail-pill";
  pill.setAttribute("aria-hidden", "true");
  nav.prepend(pill);

  const dur = cssMs("--tabs-dur", 250);
  const now = nowPerf();
  const changed = Boolean(before.railActive && before.railActive.activeIndex !== next.activeIndex && before.railActive.rect.height > 0);

  if (!reduced && changed && before.railActive) {
    activeRailSlide = { from: before.railActive.rect, to: next.rect, startedAt: now };
    slideIndicator(pill, before.railActive.rect, next.rect, false, "9px");
    return;
  }

  // Continue an in-flight rail slide if an async render happened within `dur`.
  if (!reduced && activeRailSlide && now - activeRailSlide.startedAt < dur - 24) {
    const elapsed = now - activeRailSlide.startedAt;
    const cur = lerpBox(activeRailSlide.from, activeRailSlide.to, elapsed / dur);
    slideIndicator(pill, cur, next.rect, false, "9px", dur - elapsed);
    return;
  }

  activeRailSlide = null;
  pill.style.transition = "none";
  applyBoxStyle(pill, next.rect, "9px");
  void pill.offsetWidth;
  pill.style.transition = "";
}

function hydrateTabGroups(root: HTMLElement, before: MotionBeforeSnapshot, reduced: boolean): void {
  if (typeof document?.createElement !== "function") return;
  const dur = cssMs("--tabs-dur", 250);
  const now = nowPerf();
  let idx = 0;

  root.querySelectorAll<HTMLElement>(`${PILL_GROUP_SELECTOR}, ${BAR_GROUP_SELECTOR}`).forEach((group) => {
    const key = groupKey(group, idx);
    idx += 1;
    const isBar = group.matches(BAR_GROUP_SELECTOR);
    const buttons = [...group.querySelectorAll<HTMLElement>(":scope > button")];
    const activeIndex = buttons.findIndex((b) => b.matches(ACTIVE_TAB_SELECTOR));
    if (activeIndex < 0) return;

    const activeBtn = buttons[activeIndex];
    const nextRect = readRelativeBox(group, activeBtn);
    if (nextRect.width <= 0 || nextRect.height <= 0) return;

    const prev = before.tabGroups.get(key);
    const changed = !reduced && Boolean(prev && prev.activeIndex !== activeIndex && prev.rect.width > 0);
    const radius = isBar ? undefined : (getComputedStyle(activeBtn).borderRadius || "6px");

    const indicator = document.createElement("span");
    indicator.className = isBar ? "t-tabs-bar-indicator" : "t-tabs-pill";
    indicator.setAttribute("aria-hidden", "true");
    if (isBar) {
      group.classList.add("t-tabs-ready--bar");
      group.appendChild(indicator);
    } else {
      group.classList.add("t-tabs-ready");
      group.prepend(indicator);
    }

    if (changed && prev) {
      activeTabSlides.set(key, { from: prev.rect, to: nextRect, startedAt: now });
      slideIndicator(indicator, prev.rect, nextRect, isBar, radius);
      return;
    }

    // Continue an in-flight tab slide if an async re-render fired mid-slide.
    const inFlight = activeTabSlides.get(key);
    if (!reduced && inFlight && now - inFlight.startedAt < dur - 24) {
      const elapsed = now - inFlight.startedAt;
      const cur = lerpBox(inFlight.from, inFlight.to, elapsed / dur);
      slideIndicator(indicator, cur, nextRect, isBar, radius, dur - elapsed);
      return;
    }

    activeTabSlides.delete(key);
    indicator.style.transition = "none";
    if (isBar) applyBarStyle(indicator, nextRect);
    else applyBoxStyle(indicator, nextRect, radius);
    void indicator.offsetWidth;
    indicator.style.transition = "";
  });
}

function hydrateTrendBars(root: HTMLElement, before: MotionBeforeSnapshot, reduced: boolean): void {
  if (reduced || before.trendBarHeights.length === 0) return;
  const bars = [...root.querySelectorAll<HTMLElement>(".mp-day-bar")];
  if (bars.length !== before.trendBarHeights.length) return;

  const changed: Array<{ bar: HTMLElement; from: string; to: string }> = [];
  for (let i = 0; i < bars.length; i += 1) {
    const to = bars[i].style.height || "0%";
    const from = before.trendBarHeights[i];
    if (from !== to) changed.push({ bar: bars[i], from, to });
  }
  if (changed.length === 0) return;

  for (const item of changed) {
    item.bar.style.transition = "none";
    item.bar.style.height = item.from;
  }
  void root.offsetWidth;

  const trigger = () => {
    for (const item of changed) {
      if (!item.bar.isConnected) continue;
      item.bar.style.transition = "";
      item.bar.style.height = item.to;
    }
  };
  if (typeof requestAnimationFrame === "function") requestAnimationFrame(trigger);
  else trigger();
}

function hydrateSwitchMotion(root: HTMLElement, reduced: boolean): void {
  if (!pendingSwitch) return;
  const now = nowPerf();
  if (reduced || now - pendingSwitch.createdAt > 1800) {
    pendingSwitch = null;
    return;
  }
  const input = root.querySelector<HTMLInputElement>(pendingSwitch.selector);
  const track = input?.nextElementSibling as HTMLElement | null;
  if (!input || !track || !track.classList.contains("switch-track")) return;

  // If an async IPC call hasn't committed the new checked value yet, keep waiting.
  if (input.checked !== pendingSwitch.targetChecked) return;

  const dur = input.checked ? cssMs("--toggle-dur", 350) : cssMs("--toggle-off-dur", 220);
  if (pendingSwitch.startedAt === null) {
    pendingSwitch.startedAt = now;
    track.style.setProperty("--t-anim-offset", "0ms");
    track.classList.add("t-toggle-init");
    return;
  }

  const elapsed = now - pendingSwitch.startedAt;
  if (elapsed < dur - 20) {
    track.style.setProperty("--t-anim-offset", `-${Math.round(elapsed)}ms`);
    track.classList.add("t-toggle-init");
  } else {
    pendingSwitch = null;
  }
}

function hydrateFavoritePop(root: HTMLElement, reduced: boolean): void {
  const skinId = pendingFavoriteId;
  pendingFavoriteId = null;
  if (skinId === null || reduced) return;
  root.querySelectorAll<HTMLElement>(`[data-favorite-id="${skinId}"]`).forEach((btn) => {
    btn.classList.remove("t-like-pop");
    void btn.offsetWidth;
    btn.classList.add("t-like-pop");
  });
}

function hydrateOverlays(root: HTMLElement, before: MotionBeforeSnapshot, reduced: boolean): void {
  const now = nowPerf();
  const modalDur = cssMs("--modal-open-dur", 250);
  const sheetDur = cssMs("--sheet-open-dur", 400);

  const modal = root.querySelector<HTMLElement>(".modal-backdrop");
  if (!modal) {
    activeModalEnterAt = 0;
  } else if (!reduced) {
    if (!before.hasModal) {
      activeModalEnterAt = now;
      modal.style.setProperty("--t-anim-offset", "0ms");
      modal.classList.add("t-overlay-enter");
    } else if (activeModalEnterAt > 0 && now - activeModalEnterAt < modalDur - 20) {
      modal.style.setProperty("--t-anim-offset", `-${Math.round(now - activeModalEnterAt)}ms`);
      modal.classList.add("t-overlay-enter");
    }
  }

  const hexModal = root.querySelector<HTMLElement>(".detail-backdrop.hex-backdrop");
  if (!hexModal) {
    activeHexModalEnterAt = 0;
  } else if (!reduced) {
    if (!before.hasHexModal) {
      activeHexModalEnterAt = now;
      hexModal.style.setProperty("--t-anim-offset", "0ms");
      hexModal.classList.add("t-overlay-enter");
    } else if (activeHexModalEnterAt > 0 && now - activeHexModalEnterAt < modalDur - 20) {
      hexModal.style.setProperty("--t-anim-offset", `-${Math.round(now - activeHexModalEnterAt)}ms`);
      hexModal.classList.add("t-overlay-enter");
    }
  }

  const drawer = root.querySelector<HTMLElement>(".detail-backdrop:not(.hex-backdrop)");
  if (!drawer) {
    activeSheetEnterAt = 0;
  } else if (!reduced) {
    if (!before.hasDrawer) {
      activeSheetEnterAt = now;
      drawer.style.setProperty("--t-anim-offset", "0ms");
      drawer.classList.add("t-sheet-enter");
    } else if (activeSheetEnterAt > 0 && now - activeSheetEnterAt < sheetDur - 20) {
      drawer.style.setProperty("--t-anim-offset", `-${Math.round(now - activeSheetEnterAt)}ms`);
      drawer.classList.add("t-sheet-enter");
    }
  }
}

function hydrateViewTransition(
  root: HTMLElement,
  before: MotionBeforeSnapshot,
  ctx: MotionAfterContext,
  reduced: boolean,
): void {
  if (reduced || ctx.isFirstRender) return;
  const now = nowPerf();
  const dur = cssMs("--page-slide-dur", 280);
  const changed = before.viewKey !== ctx.viewKey;

  if (changed) {
    activeViewEnter = {
      viewKey: ctx.viewKey,
      dir: ctx.viewDirection ?? "neutral",
      startedAt: now,
    };
  }

  if (!activeViewEnter || activeViewEnter.viewKey !== ctx.viewKey) return;
  const elapsed = now - activeViewEnter.startedAt;
  if (elapsed >= dur - 20) {
    activeViewEnter = null;
    return;
  }

  const target = root.querySelector<HTMLElement>(
    ".main-content > .minimal-profile, .main-content > .auto-page, .main-content > .settings-layout, .main-content > .official-ranking, .main-content > .wardrobe-stage, .companion-body > *",
  ) ?? root.querySelector<HTMLElement>(".main-content, .companion-body");
  if (!target) return;

  target.dataset.dir = activeViewEnter.dir;
  target.style.setProperty("--t-anim-offset", elapsed > 4 ? `-${Math.round(elapsed)}ms` : "0ms");
  target.classList.add("t-view-enter");

  // Add subtle rhythmic stagger to major child sections on fresh route switch (capped <= 5 items, <200ms).
  if (activeViewEnter.dir === "neutral") {
    const staggerMs = cssMs("--duration-stagger", 40);
    const sections = [...target.querySelectorAll<HTMLElement>(":scope > section, :scope > .settings-column > .settings-panel")].slice(0, 5);
    sections.forEach((sec, i) => {
      const delay = Math.max(0, i * staggerMs - elapsed);
      sec.style.setProperty("--t-stagger-delay", `${Math.round(delay)}ms`);
      sec.classList.add("t-stagger-item");
    });
  }
}

function hydrateTableSortFlip(root: HTMLElement, before: MotionBeforeSnapshot, reduced: boolean): void {
  const wasPending = pendingFlipSort;
  pendingFlipSort = false;
  if (!wasPending || reduced || before.flipTops.size === 0) return;

  const dur = cssMs("--tsort-dur", 300);
  const rows = [...root.querySelectorAll<HTMLElement>("[data-flip-key]")];
  if (rows.length > 50) return;

  const moved: HTMLElement[] = [];
  for (const row of rows) {
    const key = row.dataset.flipKey;
    if (!key) continue;
    const prevTop = before.flipTops.get(key);
    if (prevTop === undefined) continue;
    const dy = prevTop - row.getBoundingClientRect().top;
    if (Math.abs(dy) < 1) continue;
    row.classList.add("t-tsort-row");
    row.style.translate = `0 ${dy}px`;
    moved.push(row);
  }
  if (moved.length === 0) return;
  void root.offsetWidth;

  const play = () => {
    for (const row of moved) {
      if (!row.isConnected) continue;
      row.classList.add("is-moving");
      row.style.translate = "";
      window.setTimeout(() => row.classList.remove("is-moving"), dur + 40);
    }
  };
  if (typeof requestAnimationFrame === "function") requestAnimationFrame(play);
  else play();
}

/** Run after app.innerHTML is updated and icons are hydrated. */
export function applyAfterRender(
  root: HTMLElement,
  before: MotionBeforeSnapshot,
  ctx: MotionAfterContext,
): void {
  const reduced = isMotionReduced(root);
  hydrateSidebarRail(root, before, reduced);
  hydrateTabGroups(root, before, reduced);
  hydrateTrendBars(root, before, reduced);
  hydrateSwitchMotion(root, reduced);
  hydrateFavoritePop(root, reduced);
  hydrateOverlays(root, before, reduced);
  hydrateViewTransition(root, before, ctx, reduced);
  hydrateTableSortFlip(root, before, reduced);
}

/**
 * Play asymmetric exit animation on an overlay (modal 150ms, drawer 250ms)
 * before unmounting its state and re-rendering.
 */
export function closeOverlayAnimated(
  root: HTMLElement,
  selector: string,
  kind: "modal" | "sheet",
  onCommit: () => void,
): void {
  const backdrop = root.querySelector<HTMLElement>(selector);
  if (!backdrop || isMotionReduced(root) || closingOverlay) {
    onCommit();
    return;
  }
  closingOverlay = true;
  backdrop.style.removeProperty("--t-anim-offset");
  backdrop.classList.remove("t-overlay-enter", "t-sheet-enter");
  void backdrop.offsetWidth;
  backdrop.classList.add(kind === "modal" ? "t-overlay-exit" : "t-sheet-exit");
  const dur = kind === "modal"
    ? cssMs("--modal-close-dur", 150)
    : cssMs("--sheet-close-dur", 250);
  window.setTimeout(() => {
    closingOverlay = false;
    onCommit();
  }, dur);
}

/**
 * Ensure a persistent toast host exists on document.body (outside app.innerHTML)
 * so full-DOM renders never kill toast enter/exit transitions.
 */
export function ensurePersistentToast(appRoot: HTMLElement): HTMLDivElement | null {
  if (typeof document?.createElement !== "function" || !document.body) {
    return document.querySelector<HTMLDivElement>("#toast");
  }
  let toast = document.body.querySelector<HTMLDivElement>(":scope > #toast-portal");
  if (!toast) {
    toast = document.createElement("div");
    toast.id = "toast-portal";
    toast.className = "toast";
    toast.setAttribute("aria-live", "polite");
    document.body.appendChild(toast);
  }
  toast.dataset.motion = appRoot.dataset.motion ?? "true";
  return toast;
}

/** Register once to keep sliding pills aligned on window resize and iOS :active alive. */
export function bindGlobalMotionListeners(root: HTMLElement): () => void {
  const onResize = () => snapTabIndicators(root);
  const noopTouch = () => {};
  window.addEventListener("resize", onResize);
  document.addEventListener("touchstart", noopTouch, { passive: true });
  return () => {
    window.removeEventListener("resize", onResize);
    document.removeEventListener("touchstart", noopTouch);
  };
}
