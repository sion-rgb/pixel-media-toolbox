import type { ToolStatus } from "../types";
import { localized } from "../i18n";
export function AboutPage({ status, language }: { status?: ToolStatus; language: string }) {
  const l = (zh: string, en: string, ja: string) => localized(language, zh, en, ja);
  return (
    <div className="page about-page">
      <div className="about-logo">
        <span className="brand-mark large">
          <i />
          <i />
          <i />
          <i />
          <i />
        </span>
        <h1>PIXEL MEDIA TOOLBOX</h1>
        <p>Version 1.5.0 · Edit Studio Reliability &amp; Smart Editing · Windows x64</p>
      </div>
      <div className="about-grid">
        <section>
          <h2>{l("快速 + 本機 + 私密", "FAST + LOCAL + PRIVATE", "高速 + ローカル + プライベート")}</h2>
          <p>{l("媒體、OCR 與文件處理都在你的電腦上執行；只有你明確啟動網路工具時才會連線。", "Media, OCR and document processing run on your computer. Network tools connect only after an explicit action.", "メディア、OCR、文書処理はPC上で実行され、ネットワーク機能は明示的な操作時のみ接続します。")}</p>
        </section>
        <section>
          <h2>{l("引擎狀態", "ENGINE STATUS", "エンジン状態")}</h2>
          <dl>
            <div>
              <dt>FFMPEG</dt>
              <dd>{status?.ffmpeg || "Checking..."}</dd>
            </div>
            <div>
              <dt>YT-DLP</dt>
              <dd>{status?.ytDlp || "Checking..."}</dd>
            </div>
            <div>
              <dt>DENO</dt>
              <dd>{status?.deno || "Checking..."}</dd>
            </div>
            <div>
              <dt>QPDF</dt>
              <dd>{status?.qpdf || "Checking..."}</dd>
            </div>
            <div>
              <dt>PDFIUM</dt>
              <dd>{status?.pdfium || "Checking..."}</dd>
            </div>
            <div>
              <dt>EXIFTOOL</dt>
              <dd>{status?.exiftool || "Checking..."}</dd>
            </div>
            <div>
              <dt>OCR</dt>
              <dd>Tesseract 5.4 · chi_tra + eng + jpn</dd>
            </div>
          </dl>
        </section>
        <section>
          <h2>{l("負責任下載", "RESPONSIBLE DOWNLOADS", "責任あるダウンロード")}</h2>
          <p>{l("只下載你擁有或獲授權儲存的公開媒體；本程式不會繞過存取控制。", "Download only public media you own or are authorized to save. The app does not bypass access controls.", "所有または保存許可のある公開メディアのみをダウンロードしてください。アクセス制御は迂回しません。")}</p>
        </section>
        <section>
          <h2>{l("開放原始碼", "OPEN SOURCE", "オープンソース")}</h2>
          <p>{l("應用程式原始碼與原創 PIXIE 美術採 MIT 授權；隨附工具保留各自授權。", "Application source and original PIXIE artwork are MIT licensed. Bundled tools retain their own licenses.", "アプリのソースとオリジナルPIXIEアートはMITライセンスで、同梱ツールは各ライセンスを保持します。")}</p>
        </section>
      </div>
      <p className="about-footer">CUTE · USEFUL · FAST · READABLE</p>
    </div>
  );
}
