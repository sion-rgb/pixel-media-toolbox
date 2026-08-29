import { useEffect, useState } from "react";
import { chooseFolder, chooseFiles, clearAppCache, getCacheStatus } from "../services/bridge";
import type { AppSettings, CacheStatus, ToolStatus } from "../types";
import { localized, t } from "../i18n";
import { PixieHelpButton } from "../components/PixieHelpButton";

function Toggle({
  value,
  onChange,
  label,
}: {
  value: boolean;
  onChange: (value: boolean) => void;
  label: string;
}) {
  return (
    <button
      role="switch"
      aria-checked={value}
      aria-label={label}
      className={`toggle ${value ? "on" : ""}`}
      onClick={() => onChange(!value)}
    >
      <i />
    </button>
  );
}
const scales = [0.9, 1, 1.1, 1.25, 1.5];
export function SettingsPage({
  settings,
  onChange,
  toolStatus,
  onRefreshHardware,
}: {
  settings: AppSettings;
  onChange: (next: AppSettings) => void;
  toolStatus?: ToolStatus;
  onRefreshHardware: () => Promise<void>;
}) {
  const [refreshingHardware, setRefreshingHardware] = useState(false);
  const [cache, setCache] = useState<CacheStatus>();
  const [clearingCache, setClearingCache] = useState(false);
  const patch = (value: Partial<AppSettings>) =>
    onChange({ ...settings, ...value });
  const label = (key: string) => t(settings.language, key);
  const folder = async () => {
    const path = await chooseFolder();
    if (path) patch({ outputFolder: path });
  };
  const tool = async (
    key:
      | "ffmpegPath"
      | "ffprobePath"
      | "exiftoolPath"
      | "ytDlpPath"
      | "qpdfPath"
      | "pdfiumPath",
  ) => {
    const paths = await chooseFiles(false);
    if (paths[0]) patch({ [key]: paths[0] });
  };
  const refreshHardware = async () => {
    setRefreshingHardware(true);
    try {
      await onRefreshHardware();
    } finally {
      setRefreshingHardware(false);
    }
  };
  useEffect(() => {
    void getCacheStatus().then(setCache).catch(() => undefined);
  }, []);
  const clearCache = async () => {
    setClearingCache(true);
    try {
      setCache(await clearAppCache());
    } finally {
      setClearingCache(false);
    }
  };
  return (
    <div className="page settings-page">
      <header className="page-header simple">
        <div>
          <div className="eyebrow">
            <span /> {t(settings.language, "app.tagline")}
          </div>
          <h1>{label("settings.title")}</h1>
          <p>{label("settings.subtitle")}</p>
        </div>
      </header>
      <div className="settings-sections">
        <section>
          <header>
            <span>▧</span>
            <div>
              <h2>{label("settings.appearance")}</h2>
              <p>Theme · scale · motion</p>
            </div>
          </header>
          <div className="setting-row">
            <label>{label("settings.language")}</label>
            <div className="segments">
              <button
                className={settings.language === "zh-TW" ? "selected" : ""}
                onClick={() => patch({ language: "zh-TW" })}
              >
                繁體中文
              </button>
              <button
                className={settings.language === "en" ? "selected" : ""}
                onClick={() => patch({ language: "en" })}
              >
                English
              </button>
              <button
                className={settings.language === "ja" ? "selected" : ""}
                onClick={() => patch({ language: "ja" })}
              >
                日本語
              </button>
            </div>
          </div>
          <div className="setting-row">
            <label htmlFor="theme">{label("settings.theme")}</label>
            <select
              id="theme"
              value={settings.theme}
              onChange={(e) => patch({ theme: e.target.value })}
            >
              <option value="pixel-dark">DARK PIXEL</option>
              <option value="light-pixel">LIGHT PIXEL</option>
              <option value="soft-retro">SOFT RETRO</option>
              <option value="crt-green">CLASSIC ARCADE</option>
            </select>
          </div>
          <div className="setting-row stack">
            <label>{label("settings.scale")}</label>
            <div className="segments scale-segments">
              {scales.map((value) => (
                <button
                  key={value}
                  className={settings.uiScale === value ? "selected" : ""}
                  onClick={() => patch({ uiScale: value })}
                >
                  {Math.round(value * 100)}%
                </button>
              ))}
            </div>
          </div>
          <div className="setting-row">
            <label htmlFor="font-size">
              {label("settings.font")}{" "}
              <small>{Math.round(settings.fontSize * 100)}%</small>
            </label>
            <input
              id="font-size"
              type="range"
              min="0.95"
              max="1.2"
              step="0.05"
              value={settings.fontSize}
              onChange={(e) => patch({ fontSize: Number(e.target.value) })}
            />
          </div>
          <div className="setting-row">
            <label>{label("settings.animations")}</label>
            <Toggle
              label={label("settings.animations")}
              value={settings.animations}
              onChange={(animations) => patch({ animations })}
            />
          </div>
          <div className="setting-row">
            <label>{label("settings.reduced")}</label>
            <Toggle
              label={label("settings.reduced")}
              value={settings.reducedMotion}
              onChange={(reducedMotion) => patch({ reducedMotion })}
            />
          </div>
        </section>
        <section>
          <header>
            <span>PX</span>
            <div>
              <h2>{label("settings.pixie")}</h2>
              <p>Local contextual helper</p>
            </div>
          </header>
          <div className="setting-row">
            <label>PIXIE</label>
            <Toggle
              label="PIXIE"
              value={
                settings.assistantEnabled &&
                settings.assistantDisplay !== "hidden"
              }
              onChange={(value) =>
                patch({
                  assistantEnabled: value,
                  assistantDisplay: value ? "docked" : "hidden",
                })
              }
            />
          </div>
          <div className="setting-row">
            <label>PIXIE ANIMATIONS</label>
            <Toggle
              label="PIXIE animations"
              value={settings.assistantAnimations}
              onChange={(assistantAnimations) => patch({ assistantAnimations })}
            />
          </div>
          <div className="setting-row">
            <label>{label("settings.assistantSounds")}</label>
            <Toggle
              label={label("settings.assistantSounds")}
              value={settings.assistantSounds}
              onChange={(assistantSounds) => patch({ assistantSounds })}
            />
          </div>
        </section>
        <section>
          <header>
            <span>♫</span>
            <div>
              <h2>{label("settings.audio")}</h2>
              <p>SFX · BGM · volume</p>
            </div>
          </header>
          <div className="setting-row">
            <label>{label("settings.sfx")}</label>
            <Toggle
              label={label("settings.sfx")}
              value={settings.uiSounds}
              onChange={(uiSounds) => patch({ uiSounds })}
            />
          </div>
          <div className="setting-row">
            <label>{label("settings.bgm")}</label>
            <Toggle
              label={label("settings.bgm")}
              value={settings.bgm}
              onChange={(bgm) => patch({ bgm })}
            />
          </div>
          <div className="setting-row">
            <label htmlFor="volume">
              {label("settings.volume")}{" "}
              <small>{Math.round(settings.volume * 100)}%</small>
            </label>
            <input
              id="volume"
              type="range"
              min="0"
              max="0.8"
              step="0.05"
              value={settings.volume}
              onChange={(e) => patch({ volume: Number(e.target.value) })}
            />
          </div>
        </section>
        <section>
          <header>
            <span>↗</span>
            <div>
              <h2>{label("settings.output")}</h2>
              <p>Folders and naming</p>
            </div>
          </header>
          <div className="setting-row">
            <label>
              {label("settings.outputFolder")}
              <small>{settings.outputFolder || "Pixel Media Output"}</small>
            </label>
            <button className="field-button" onClick={folder}>
              {label("common.folder")}…
            </button>
          </div>
        </section>
        <section className="hardware-settings-section">
          <header>
            <span>⚡</span>
            <div>
              <h2>{label("settings.performance")}</h2>
              <p>
                {toolStatus?.hardwareDevices
                  .filter((device) => device.kind === "gpu")
                  .map((device) => device.name)
                  .join(" · ") ||
                  "CPU fallback available"}
              </p>
            </div>
          </header>
          <div className="setting-row">
            <label>HARDWARE ACCELERATION <PixieHelpButton optionId="hardware-acceleration" label="HARDWARE ACCELERATION"/></label>
            <select
              value={settings.hardwareAcceleration}
              onChange={(e) => patch({ hardwareAcceleration: e.target.value })}
            >
              <option value="auto">AUTO — USE ALL AVAILABLE HARDWARE</option>
              <option value="cpu">CPU · COMPATIBILITY</option>
              {settings.advancedMode &&
                toolStatus?.hardwareCapabilities
                  .filter((item) => item.usable)
                  .map((item) => (
                    <option key={item.id} value={item.id}>
                      {item.label}
                    </option>
                  ))}
            </select>
          </div>
          <div className="setting-row stack">
            <label>
              {localized(
                settings.language,
                "智慧多硬件排程",
                "SMART MULTI-HARDWARE SCHEDULER",
                "スマート・マルチハードウェア",
              )}
            </label>
            <small>
              {localized(
                settings.language,
                "自動模式按實際能力和目前負載分配解碼、分析、獨立工作與最終編碼；單一成品仍使用一個一致的最終編碼器。",
                "AUTO assigns decoding, analysis, independent jobs and final encoding by real capability and current load. One output still uses one consistent final encoder.",
                "AUTO は実際の能力と負荷に応じてデコード、解析、独立ジョブ、最終エンコードを割り当てます。1つの出力には1つの最終エンコーダーを使います。",
              )}
            </small>
          </div>
          {settings.advancedMode && <div className="hardware-diagnostics">
            <header>
              <div><b>{localized(settings.language, "偵測到的裝置", "DETECTED DEVICES", "検出デバイス")}</b><small>{toolStatus?.scheduler.busyAssignments || 0} BUSY · {toolStatus?.scheduler.availableSlots || 1} SCHEDULER SLOTS</small></div>
              <button className="field-button" disabled={refreshingHardware} onClick={() => void refreshHardware()}>{refreshingHardware ? localized(settings.language, "測試中…", "TESTING…", "テスト中…") : localized(settings.language, "重新測試硬件", "RE-TEST HARDWARE", "ハードウェア再テスト")}</button>
            </header>
            <div className="hardware-device-list">
              {toolStatus?.hardwareDevices.map((device) => <article className={`hardware-device ${device.status}`} key={device.id}>
                <header><div><strong>{device.name}</strong><small>{device.vendor} · {device.kind === "gpu" ? `GPU ${device.index}` : "SOFTWARE"}{device.driverVersion ? ` · DRIVER ${device.driverVersion}` : ""}</small></div><span>{device.status.toUpperCase()}</span></header>
                <p><b>CURRENT ROLE</b><span>{device.currentRole.toUpperCase()}</span>{device.runningJobs > 0 && <em>{device.runningJobs} BUSY</em>}</p>
                <div className="hardware-interfaces">
                  {device.interfaces.map((item) => <span key={`${device.id}-${item.name}`} title={item.detail}><b>{item.name}</b><i className={item.runtimeStatus}>{item.runtimeStatus.toUpperCase()}</i></span>)}
                </div>
                <div className="hardware-codecs">
                  {device.capabilities.map((capability) => <div key={`${device.id}-${capability.codec}`}>
                    <b>{capability.codec === "hevc" ? "HEVC / H.265" : capability.codec.toUpperCase()}</b>
                    <span>DECODE <i className={capability.decodeStatus}>{capability.decodeHardwareSupport === "unsupported" ? "UNSUPPORTED BY GPU" : capability.decodeStatus.toUpperCase()}</i></span>
                    <small className={capability.decodeStatus}>{capability.decodeDetail}</small>
                    <span>ENCODE <i className={capability.encodeStatus}>{capability.encodeHardwareSupport === "unsupported" ? "UNSUPPORTED BY GPU" : capability.encodeStatus.toUpperCase()}</i></span>
                    <small className={capability.encodeStatus}>{capability.encodeDetail}</small>
                  </div>)}
                </div>
              </article>)}
            </div>
            <small className="hardware-diagnostic-note">{localized(settings.language, "診斷會分開顯示實體 GPU 能力、封裝內 FFmpeg 元件，以及真實 runtime 測試結果。READY 代表實際測試已通過；UNSUPPORTED BY GPU 不會被誤報為 driver 失敗。", "Diagnostics separate physical GPU capability, bundled FFmpeg components and real runtime results. READY means the execution probe passed; UNSUPPORTED BY GPU is not misreported as a driver failure.", "診断では物理 GPU の能力、同梱 FFmpeg コンポーネント、実際のランタイム結果を分けて表示します。READY は実行テスト成功、UNSUPPORTED BY GPU はドライバー障害とは区別されます。")}</small>
          </div>}
        </section>
        <section>
          <header>
            <span>⌘</span>
            <div>
              <h2>{label("settings.advanced")}</h2>
              <p>Engine and diagnostic controls</p>
            </div>
          </header>
          <div className="setting-row">
            <label>{label("settings.mode")}</label>
            <Toggle
              label={label("settings.mode")}
              value={settings.advancedMode}
              onChange={(advancedMode) => patch({ advancedMode })}
            />
          </div>
          <div className="setting-row">
            <label>
              {localized(settings.language, "暫存快取", "TEMPORARY CACHE", "一時キャッシュ")}
              <small>
                {cache
                  ? `${(cache.bytes / 1024 / 1024).toFixed(1)} MB · ${cache.files} FILES · ${cache.mediaEntries} MEDIA ENTRIES`
                  : localized(settings.language, "計算中…", "CALCULATING…", "計算中…")}
              </small>
            </label>
            <button className="field-button" disabled={clearingCache} onClick={() => void clearCache()}>
              {clearingCache
                ? localized(settings.language, "清理中…", "CLEARING…", "削除中…")
                : localized(settings.language, "清除快取", "CLEAR CACHE", "キャッシュを削除")}
            </button>
          </div>
          {settings.advancedMode && (
            <div className="advanced-paths">
              {(
                [
                  "ffmpegPath",
                  "ffprobePath",
                  "exiftoolPath",
                  "ytDlpPath",
                  "qpdfPath",
                  "pdfiumPath",
                ] as const
              ).map((key) => (
                <label key={key}>
                  {key.replace("Path", "").toUpperCase()}
                  <div>
                    <input
                      value={settings[key]}
                      placeholder="Bundled"
                      onChange={(e) => patch({ [key]: e.target.value })}
                    />
                    <button onClick={() => tool(key)}>…</button>
                  </div>
                </label>
              ))}
            </div>
          )}
        </section>
      </div>
    </div>
  );
}
