import { chooseFolder, chooseFiles } from "../services/bridge";
import type { AppSettings, ToolStatus } from "../types";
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
}: {
  settings: AppSettings;
  onChange: (next: AppSettings) => void;
  toolStatus?: ToolStatus;
}) {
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
        <section>
          <header>
            <span>⚡</span>
            <div>
              <h2>{label("settings.performance")}</h2>
              <p>
                {toolStatus?.hardwareEncoders.join(" · ") ||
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
              <option value="auto">AUTO · BEST WORKING PATH</option>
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
                "實際能力測試",
                "RUNTIME CAPABILITY TEST",
                "実行時能力テスト",
              )}
            </label>
            <small>
              {localized(
                settings.language,
                "只顯示目前硬件與驅動可成功初始化的編碼器。GPU 失敗會自動用 CPU 重試。",
                "Only encoders that initialize on the current hardware and driver are shown. GPU failures retry on CPU.",
                "現在のハードウェアとドライバーで初期化できるエンコーダーのみ表示します。GPU失敗時はCPUで再試行します。",
              )}
            </small>
          </div>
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
