import { useMemo } from "react";
import type { HistoryItem, NavId } from "../types";
import { DropZone } from "../components/DropZone";
import { fileName } from "../utils/format";
import { t, localized } from "../i18n";
import { toolById } from "../data/tools";

const mediaPattern = /[.](mp4|mov|mkv|avi|webm|m4v|mpg|mpeg|mts|m2ts|ts|mxf|wmv|flv|3gp|jpe?g|png|webp|avif|heic|heif|hif|tiff?|bmp|gif)$/i;
const audioPattern = /[.](mp3|wav|m4a|aac|flac|ogg|opus|aiff?|alac|wma|ac3|eac3)$/i;
const documentPattern = /[.](pdf|html?|md|markdown)$/i;

export function HomePage({ files, language, recent, onFiles, onNavigate, onQuickTool }: {
  files: string[];
  language: string;
  recent: HistoryItem[];
  onFiles: (paths: string[]) => void;
  onNavigate: (id: NavId) => void;
  onQuickTool: (id: string) => void;
}) {
  const l = (zh: string, en: string, ja: string) => localized(language, zh, en, ja);
  const suggestion = useMemo(() => {
    const media = files.filter((path) => mediaPattern.test(path));
    const audio = files.filter((path) => audioPattern.test(path));
    const docs = files.filter((path) => documentPattern.test(path));
    if (media.length > 1 && audio.length) return "edit";
    if (docs.length && docs.length === files.length) return "document";
    if (media.length || audio.length) return "convert";
    return "";
  }, [files]);
  const secondary: { nav?: NavId; tool?: string; icon: string; title: string; text: string }[] = [
    { nav: "document", icon: "DOC", title: l("文件與 OCR", "DOCUMENTS + OCR", "文書 + OCR"), text: l("PDF、HTML、Markdown、PPTX 與文字辨識", "PDF, HTML, Markdown, PPTX and text recognition", "PDF、HTML、Markdown、PPTX、文字認識") },
    { nav: "subtitle", icon: "▤", title: l("字幕", "SUBTITLES", "字幕"), text: l("轉換、修復、QC 與燒錄", "Convert, repair, QC and burn captions", "変換、修復、QC、焼き込み") },
    { nav: "download", icon: "↓", title: l("下載", "DOWNLOAD", "ダウンロード"), text: l("儲存你有權下載的公開媒體", "Save public media you are allowed to download", "保存権限のある公開メディア") },
    { nav: "workflow", icon: "◇", title: l("工作流程", "WORKFLOW", "ワークフロー"), text: l("配方與監看資料夾", "Recipes and Watch Folder", "レシピと監視フォルダー") },
    { nav: "design", icon: "✦", title: l("設計／網站", "DESIGN / WEB", "デザイン／ウェブ"), text: l("社交尺寸、色彩、SVG 與網站檢查", "Social sizes, colors, SVG and web checks", "SNSサイズ、色、SVG、ウェブ検査") },
    { tool: "image.privacy_clean", icon: "◉", title: "PRIVACY CLEAN", text: l("分享前清除私人 metadata", "Remove private metadata before sharing", "共有前に個人メタデータを削除") },
  ];
  return <div className="page home-page home-v14">
    <header className="home-hero"><div><div className="eyebrow"><span/> {t(language,"app.tagline")}</div><h1>PIXEL MEDIA <em>TOOLBOX</em></h1><p>{l("把檔案變成你需要的格式，或直接建立一條影片。", "Turn a file into what you need, or create a video in one coherent studio.", "ファイルを必要な形式へ変換、または一つのスタジオで動画を作成。")}</p></div><div className="mission-chip"><b>{t(language,"common.ready")}</b><span>14</span></div></header>
    <DropZone files={files} onFiles={onFiles} language={language} multi hint={l("放入媒體、PDF、HTML 或 Markdown；我們會建議下一步", "Drop media, PDF, HTML or Markdown and get a useful next step", "メディア、PDF、HTML、Markdownを追加すると次の操作を提案")}/>
    {suggestion && <div className="home-smart-suggestion"><span>✦</span><div><b>{suggestion === "edit" ? l("建立影片或 Auto Edit？", "CREATE VIDEO OR AUTO EDIT?", "動画作成またはAuto Edit？") : suggestion === "document" ? l("開啟文件工具？", "OPEN DOCUMENT ACTIONS?", "文書ツールを開きますか？") : l("查看有效轉換？", "SEE VALID CONVERSIONS?", "有効な変換を表示？")}</b><p>{suggestion === "edit" ? l("偵測到多個視覺素材和音樂；你仍可選擇普通轉換。", "Multiple visual files plus music were detected. You can still choose normal conversion.", "複数の映像素材と音楽を検出しました。通常変換も選べます。") : l("不會自動開始，先讓你確認。", "Nothing starts automatically; you stay in control.", "自動開始せず、先に確認できます。")}</p></div><button onClick={() => onNavigate(suggestion as NavId)}>{l("開啟", "OPEN", "開く")} →</button>{suggestion === "edit" && <button onClick={() => onNavigate("convert")}>{l("轉換", "CONVERT", "変換")}</button>}</div>}
    <section className="home-primary-actions"><button onClick={() => onNavigate("convert")}><span>⇄</span><div><small>01</small><h2>{l("轉換檔案", "CONVERT FILES", "ファイル変換")}</h2><p>{l("放入媒體，再選擇它要變成甚麼。影片可變音訊、圖片或動畫。", "Drop media and choose what it should become—video, audio, image or animation.", "メディアを追加し、動画・音声・画像・アニメーションの出力を選択。")}</p></div><i>›</i></button><button onClick={() => onNavigate("edit")}><span>✂</span><div><small>02</small><h2>{l("編輯影片", "EDIT VIDEO", "動画編集")}</h2><p>{l("手動建立，或讓 Auto Edit 先做初剪，再調整畫面、文字與音樂。", "Create manually or let Auto Edit make the first cut, then refine visuals, text and music.", "手動作成またはAuto Editの初稿から、映像・文字・音楽を調整。")}</p></div><i>›</i></button></section>
    <section className="home-secondary"><header><h2>{l("其他本機工具", "MORE LOCAL TOOLS", "その他のローカルツール")}</h2><span>{l("需要時才展開", "THERE WHEN YOU NEED THEM", "必要なときに")}</span></header><div>{secondary.map((item)=><button key={item.title} onClick={()=>item.tool?onQuickTool(item.tool):onNavigate(item.nav!)}><span>{item.icon}</span><b>{item.title}</b><small>{item.text}</small><i>›</i></button>)}</div></section>
    <section className="home-recent-v14"><header><h2>{l("最近輸出", "RECENT OUTPUTS", "最近の出力")}</h2><button onClick={()=>onNavigate("recent")}>{l("查看全部", "VIEW ALL", "すべて表示")}</button></header>{recent.length?<div>{recent.slice(0,3).map((item)=><button key={item.id} onClick={()=>onNavigate("recent")}><span>✓</span><div><b>{toolById(item.action)?.title||item.action}</b><small>{fileName(item.outputPath)}</small></div></button>)}</div>:<p>{l("完成的輸出會顯示在這裡。", "Completed outputs will appear here.", "完了した出力がここに表示されます。")}</p>}</section>
  </div>;
}
