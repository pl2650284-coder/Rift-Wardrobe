import {
  currentAccentHex,
  isHexColor,
  normalizeAccent,
  PRESET_ACCENTS,
  resolveTheme,
  type ThemeMode,
} from "../theme";

export type AppUpdateStatus = "idle" | "checking" | "up-to-date" | "available" | "downloading" | "installing" | "error";

export type SettingsViewProps = {
  themeMode: ThemeMode;
  accentColor: string;
  compactMode: boolean;
  animationsEnabled: boolean;
  autoPopupCompanion: boolean;
  companionAlwaysOnTop: boolean;
  autoAccept: boolean;
  autoSkin: boolean;
  notifyEnabled: boolean;
  launchAtStartup: boolean;
  appVersion: string;
  updateStatus: AppUpdateStatus;
  updateVersion: string | null;
  updatePercent: number | null;
  updateError: string | null;
  preferenceRow: (key: string, title: string, checked: boolean) => string;
  autoAcceptDelaySelect: () => string;
  escape: (value: string) => string;
  icon: (name: string, size?: number) => string;
};

export function renderSettingsView({
  themeMode,
  accentColor,
  compactMode,
  animationsEnabled,
  autoPopupCompanion,
  companionAlwaysOnTop,
  autoAccept,
  autoSkin,
  notifyEnabled,
  launchAtStartup,
  appVersion,
  updateStatus,
  updateVersion,
  updatePercent,
  updateError,
  preferenceRow,
  autoAcceptDelaySelect,
  escape,
  icon,
}: SettingsViewProps): string {
  const normalizedAccent = normalizeAccent(accentColor);
  const customActive = isHexColor(normalizedAccent);
  const pickerHex = currentAccentHex(normalizedAccent);
  const resolvedMode = resolveTheme(themeMode);
  const updateBusy = updateStatus === "checking" || updateStatus === "downloading" || updateStatus === "installing";
  const updateStateLabel = updateStatus === "checking"
    ? "检查中…"
    : updateStatus === "up-to-date"
      ? "已是最新版"
      : updateStatus === "available" && updateVersion
        ? `可更新 v${updateVersion}`
        : updateStatus === "downloading"
          ? `下载中${updatePercent !== null ? ` ${updatePercent}%` : "…"}`
          : updateStatus === "installing"
            ? "正在覆盖安装并重启…"
            : updateStatus === "error"
              ? (updateError ?? "检查失败")
              : `v${appVersion}`;
  return `
    <section class="settings-layout">
      <div class="settings-column">
        <article class="settings-panel">
          <header class="panel-heading"><div><h2>外观</h2></div></header>
          <div class="preference-content">
            <div class="preference-row preference-row--static">
              <span><strong>主题模式</strong></span>
              <div class="theme-choice">
                <button class="theme-option ${themeMode === "system" ? "theme-option--active" : ""}" data-theme="system">${icon("monitor", 13)}跟随系统</button>
                <button class="theme-option ${themeMode === "dark" ? "theme-option--active" : ""}" data-theme="dark">${icon("moon", 13)}深色</button>
                <button class="theme-option ${themeMode === "light" ? "theme-option--active" : ""}" data-theme="light">${icon("sun", 13)}浅色</button>
              </div>
            </div>
            <div class="preference-row preference-row--palette">
              <div class="theme-palette-head">
                <span>
                  <strong>主题配色</strong>
                  <small>切换整套界面底色、卡片与文字配色</small>
                </span>
                <label class="custom-color-picker ${customActive ? "is-active" : ""}" title="自定义主色并自动推导整套界面配色">
                  <input type="color" value="${escape(pickerHex)}" data-custom-accent aria-label="自定义主题配色" />
                  <span class="num">${customActive ? escape(pickerHex.toUpperCase()) : "自定义"}</span>
                </label>
              </div>
              <div class="theme-palette-grid" role="radiogroup" aria-label="预设主题配色">
                ${PRESET_ACCENTS.map((c) => {
                  const swatches = resolvedMode === "dark" ? c.darkSwatches : c.lightSwatches;
                  const active = normalizedAccent === c.id;
                  return `<button class="theme-chip ${active ? "theme-chip--active" : ""}" data-accent="${c.id}" role="radio" aria-checked="${active ? "true" : "false"}" title="${c.label}">
                    <span class="theme-chip-swatches" style="--chip-bg:${swatches[0]}">
                      <i style="background:${swatches[2]}"></i>
                    </span>
                    <span class="theme-chip-label">${c.label}</span>
                  </button>`;
                }).join("")}
              </div>
            </div>
            ${preferenceRow("compact", "紧凑布局", compactMode)}
            ${preferenceRow("animations", "界面动效", animationsEnabled)}
          </div>
        </article>
        <article class="settings-panel">
          <header class="panel-heading"><div><h2>数据</h2></div></header>
          <div class="preference-content">
            <div class="preference-row preference-row--button">
              <span><strong>图片缓存</strong></span>
              <button class="secondary-button" data-action="clear-image-cache">清理缓存</button>
            </div>
            <div class="preference-row preference-row--button">
              <span><strong>恢复默认设置</strong></span>
              <button class="secondary-button" data-action="reset-preferences">恢复默认</button>
            </div>
          </div>
        </article>
      </div>
      <div class="settings-column">
        <article class="settings-panel">
          <header class="panel-heading"><div><h2>辅助与小窗</h2></div></header>
          <div class="preference-content">
            ${preferenceRow("autoPopupCompanion", "选人时自动弹出小窗", autoPopupCompanion)}
            ${preferenceRow("companionPin", "伴随小窗悬浮显示", companionAlwaysOnTop)}
            ${preferenceRow("autoAccept", "自动接受对局", autoAccept)}
            <div class="preference-row"><span><strong>自动接受延迟</strong></span>${autoAcceptDelaySelect()}</div>
            ${preferenceRow("autoSkin", "自动应用上次皮肤", autoSkin)}
            ${preferenceRow("notify", "桌面通知", notifyEnabled)}
            ${preferenceRow("launchAtStartup", "开机启动", launchAtStartup)}
          </div>
        </article>
        <article class="settings-panel">
          <header class="panel-heading dl-panel-head">
            <div><h2>版本与更新</h2></div>
            <span class="dl-badge ${updateStatus === "available" ? "dl-badge--ok" : updateStatus === "error" ? "dl-badge--danger" : ""} num">${escape(updateStateLabel)}</span>
          </header>
          <div class="preference-content">
            <div class="preference-row preference-row--static">
              <span><strong>当前版本</strong></span>
              <span class="toolkit-status-val num">v${escape(appVersion)}</span>
            </div>
            <div class="preference-row preference-row--button">
              <span><strong>应用更新</strong></span>
              <div class="tk-inline">
                ${updateStatus === "available" && updateVersion
                  ? `<button class="primary-button" data-action="install-update" ${updateBusy ? "disabled" : ""}>覆盖更新 v${escape(updateVersion)}</button>`
                  : ""}
                <button class="secondary-button" data-action="check-update" ${updateBusy ? "disabled" : ""}>${updateStatus === "checking" ? "检查中…" : "检查更新"}</button>
              </div>
            </div>
            ${(updateStatus === "downloading" || updateStatus === "installing")
              ? `<div class="update-progress-wrap">
                  <div class="mp-track"><div class="mp-fill" style="width:${updatePercent ?? 15}%"></div></div>
                </div>`
              : ""}
          </div>
        </article>
      </div>
    </section>`;
}
