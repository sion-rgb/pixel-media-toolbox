import { normalizeLocale } from "../i18n";

export type LocalHelp = { zh: string; en: string; ja: string };
export type PixieHelpPriority = "error" | "processing" | "success" | "context" | "tool" | "idle";
export type PixieHelpDetail = {
  message?: LocalHelp;
  toolId?: string;
  optionId?: string;
  contextId?: string;
  priority?: PixieHelpPriority;
  duration?: number;
  label?: string;
  image?: string;
};

const h = (zh: string, en: string, ja: string): LocalHelp => ({ zh, en, ja });

export const toolHelp: Record<string, LocalHelp> = {
  "media.convert": h("放入媒體後，我會檢查實際串流並只顯示可用輸出。適合任何格式轉換、抽取音訊或影格，結果會另存新檔。", "Drop media and I will inspect its actual streams, then show only valid outputs. Use it for format conversion, audio extraction or frames; every result is saved as a new file.", "メディアの実ストリームを解析し、有効な出力だけを表示します。形式変換、音声・フレーム抽出に使い、結果は新規保存します。"),
  "video.edit_studio": h("建立手動影片專案，或讓 Auto Edit 先按節拍做出初剪。之後可在同一時間軸調整畫面、文字和音樂並匯出完成影片。", "Start a manual video project or let Auto Edit make a beat-synced first cut. Refine visuals, text and music on one timeline, then export a finished video.", "手動動画プロジェクトを開始するか、Auto Edit でビート同期の初稿を作ります。同じタイムラインで映像・文字・音楽を調整して完成動画を書き出します。"),
  "video.compress": h("影片太大、不方便傳送或儲存時使用。它會建立容量較小的新影片並保留原檔。", "Use this when a video is too large to share or store. You get a smaller new video while the original stays untouched.", "動画が大きすぎて共有や保存が難しいときに使います。元ファイルを残したまま、小さい動画を新規作成します。"),
  "video.convert": h("把影片轉成 MP4、MOV、MKV 等常用格式，適合解決裝置或軟件不相容。輸出是新的相容影片。", "Convert video to MP4, MOV, MKV and other common formats when a device or app cannot open it. The result is a new compatible video.", "動画を MP4、MOV、MKV などへ変換し、機器やアプリの互換性問題を解消します。互換性の高い動画を新規出力します。"),
  "video.quick_edit": h("快速完成裁剪、裁切、旋轉、換音軌、浮水印或燒錄字幕。適合不想開大型剪片軟件的小修改，會輸出一條新影片。", "Trim, crop, rotate, replace audio, add a watermark or burn subtitles without opening a full editor. You get a newly exported video.", "大がかりな編集ソフトを使わず、トリム、クロップ、回転、音声差し替え、透かし、字幕焼き込みを行い、新しい動画を書き出します。"),
  "video.photo_video": h("加入相片、影片和音樂後，系統會分析節奏與素材，自動剪出初稿；之後只需修改不滿意的片段。輸出是一條完成的音樂蒙太奇影片。", "Add photos, videos and music to build an automatic beat-synced draft, then adjust only the moments you dislike. The result is a finished montage video.", "写真・動画・音楽を追加すると、リズムと素材を解析して自動ドラフトを作ります。気になる部分だけ直し、完成したモンタージュ動画を書き出せます。"),
  "video.resize": h("把影片改成橫向、直向、正方形或社交平台比例。適合一片多用，會輸出指定尺寸的新影片。", "Resize a video for landscape, vertical, square or social formats. Use it to repurpose one edit into a new correctly sized video.", "動画を横長、縦長、正方形、SNS向け比率へ変更します。1本の動画から指定サイズの新しい動画を作れます。"),
  "video.extract_audio": h("只需要影片中的聲音時使用。它會把音軌另存成 MP3、WAV 等音訊檔。", "Use this when you only need the sound from a video. It saves the audio track as MP3, WAV or another audio file.", "動画から音声だけ必要なときに使います。音声トラックを MP3、WAV などで保存します。"),
  "video.extract_frames": h("從影片擷取一張縮圖或連續影格。適合做封面、預覽或逐格檢查，輸出為編號圖片。", "Extract one thumbnail or a sequence of frames for covers, previews or frame inspection. The output is one or more numbered images.", "動画からサムネイル1枚、または連続フレームを抽出します。カバーや確認用の番号付き画像を出力します。"),
  "video.merge": h("按目前順序把多條相容影片接成一條。適合合併分段錄影，輸出是一條新影片。", "Join compatible clips in the displayed order. Use it for segmented recordings and get one new combined video.", "互換性のある複数動画を表示順に連結します。分割録画を1本の新しい動画にまとめられます。"),
  "image.webp_avif": h("把圖片轉成網站常用的 WebP 或 AVIF，通常能減少容量。輸出是適合網頁使用的新圖片。", "Create WebP or AVIF images for websites, usually with a smaller file size. You get new web-ready images.", "画像を WebP または AVIF に変換し、通常は容量を小さくします。ウェブ向けの新しい画像を出力します。"),
  "image.resize": h("調整單張或整批圖片尺寸，同時保持比例。適合網站、社交平台或交付規格，會另存新圖片。", "Resize one image or a batch while preserving proportions. Use it for web, social or delivery dimensions and get new image files.", "比率を保ちながら1枚または一括でサイズ変更します。ウェブ、SNS、納品用の新しい画像を作成します。"),
  "image.compress": h("圖片容量太大時用來減小檔案，同時保留實用畫質。輸出是較小的新圖片。", "Reduce image file size while retaining useful quality. The result is a smaller new image.", "実用的な画質を保ちながら画像容量を減らします。小さい新規画像を出力します。"),
  "image.convert": h("在 JPG、PNG、WebP、AVIF、TIFF、BMP、GIF 間轉換。適合格式不相容時，輸出是所選格式的新圖片。", "Convert between JPG, PNG, WebP, AVIF, TIFF, BMP and GIF. Use it for format compatibility and get a new image in the chosen format.", "JPG、PNG、WebP、AVIF、TIFF、BMP、GIF を相互変換します。選択形式の新しい画像を出力します。"),
  "image.crop": h("從圖片中保留需要的區域，不會拉伸內容。適合重新構圖或指定比例，輸出是裁切後的新圖片。", "Keep only the part of an image you need without stretching it. Use it to reframe or match an aspect ratio and get a cropped copy.", "画像を引き伸ばさず、必要な範囲だけ残します。構図や比率を整えた新しい画像を出力します。"),
  "image.metadata": h("查看相機、日期、GPS 等 EXIF 資料，並可另存清理後的副本。原圖不會被修改。", "Inspect camera, date, GPS and other EXIF details, then optionally save a cleaned copy. The original is not changed.", "カメラ、日時、GPS などの EXIF を確認し、必要なら消去済みコピーを保存します。元画像は変更しません。"),
  "image.privacy_clean": h("準備把相片、影片或音訊傳給別人時使用。它會清除 GPS、相機資料及其他私人 Metadata，並另存乾淨檔案，不會修改原檔。", "Use this before sharing photos, videos or audio. It removes GPS, device details and other private metadata into a clean copy without changing the original.", "写真・動画・音声を共有する前に、GPS、機器情報などの個人メタデータを消去したコピーを作ります。元ファイルは変更しません。"),
  "image.duplicates": h("找出完全相同或外觀看起來相近的本機圖片。適合整理相簿，結果是可檢查的重複群組，不會自動刪除。", "Find exact and visually similar local images for library cleanup. You get reviewable duplicate groups and nothing is deleted automatically.", "同一または見た目が近いローカル画像を探します。確認用グループを表示し、自動削除はしません。"),
  "audio.convert": h("把音訊轉成 MP3、WAV、AAC、FLAC 等格式。適合播放或交付不相容時，輸出是新音訊檔。", "Convert audio to MP3, WAV, AAC, FLAC and other formats for playback or delivery compatibility. You get a new audio file.", "音声を MP3、WAV、AAC、FLAC などへ変換します。再生や納品に合う新しい音声ファイルを作ります。"),
  "audio.normalize": h("把不同片段忽大忽細的音量拉到較一致，適合訪問、Podcast 或不同來源的錄音。輸出是音量較平穩的新音訊。", "Make uneven loudness more consistent for interviews, podcasts or mixed recordings. The result is a new, more even audio file.", "インタビュー、Podcast、複数ソースの録音で音量差を整えます。より均一な新しい音声を出力します。"),
  "audio.trim": h("用播放預覽和範圍控制保留需要的聲音。適合剪走開頭或結尾，輸出是裁剪後的新音訊。", "Keep the part of an audio recording you need using playback and range controls. You get a newly trimmed audio file.", "再生と範囲指定で必要な音声だけ残します。前後を切った新しい音声ファイルを出力します。"),
  "audio.extract": h("從含多條音軌的影片或媒體中選一條另存。輸出是所選音軌的新音訊檔。", "Choose one audio stream from media containing multiple tracks and save it as a new audio file.", "複数音声トラックを含むメディアから1本を選び、新しい音声ファイルとして保存します。"),
  "pdf.merge": h("按列表順序合併多份 PDF。適合整理報告或掃描文件，輸出是一份新 PDF。", "Combine multiple PDFs in the displayed order. Use it for reports or scans and get one new PDF.", "複数 PDF を一覧順に結合します。レポートやスキャンを1つの新しい PDF にまとめます。"),
  "pdf.compress": h("減少 PDF 內圖片和資料流容量，文字仍盡量保持清晰。輸出是較小的新 PDF。", "Reduce embedded image and stream size while keeping text clear where possible. You get a smaller new PDF.", "PDF 内の画像とストリームを圧縮し、文字の鮮明さをできるだけ保ちます。小さい新規 PDF を出力します。"),
  "pdf.reorder": h("預覽並拖動 PDF 頁面，也可旋轉或移除頁面。輸出是按新順序排列的 PDF。", "Preview and drag PDF pages, rotate them or remove unwanted pages. The result is a new reordered PDF.", "PDF ページをプレビューして並べ替え、回転や除外もできます。新しい順序の PDF を出力します。"),
  "pdf.split": h("按頁面、範圍或固定頁數拆分 PDF。輸出是一組編號的新 PDF。", "Split a PDF by page, range or fixed page count. The output is a numbered set of new PDFs.", "PDF をページ、範囲、固定ページ数で分割します。番号付きの新しい PDF 群を出力します。"),
  "pdf.images_to_pdf": h("把多張圖片按順序製成 PDF，每張圖片一頁。輸出是一份新 PDF。", "Turn ordered images into a PDF with one image per page. You get one new PDF.", "複数画像を順番に並べ、1画像1ページの新しい PDF を作成します。"),
  "pdf.to_images": h("把 PDF 每頁轉成 PNG、JPG 或 WebP。適合分享、預覽或再編輯，輸出是編號圖片。", "Render every PDF page as PNG, JPG or WebP for sharing, previewing or editing. The output is a numbered image set.", "PDF の各ページを PNG、JPG、WebP に変換します。共有や編集用の番号付き画像を出力します。"),
  "document.pdf_to_pptx": h("把 PDF 製成 PowerPoint，可選優先保持外觀或嘗試重建可編輯內容。輸出是新的 PPTX。", "Turn a PDF into PowerPoint using visual-fidelity or editable best-effort mode. You get a new PPTX file.", "PDF を PowerPoint に変換し、見た目優先または編集可能な再構成を選べます。新しい PPTX を出力します。"),
  "document.html_to_pdf": h("把本機 HTML、資料夾或允許的網址按瀏覽器外觀輸出成 PDF。適合保存網頁版面，結果是一份 PDF。", "Render local HTML, folders or permitted URLs into PDF using browser layout. Use it to preserve a page and get a new PDF.", "ローカル HTML、フォルダー、許可 URL をブラウザー表示に近い PDF へ変換します。新しい PDF を出力します。"),
  "document.html_to_pptx": h("把 HTML 區段轉成簡報投影片。適合把網頁式內容整理成簡報，輸出是 PPTX。", "Turn HTML sections into presentation slides. Use it for web-style content and get a new PPTX deck.", "HTML のセクションをプレゼンテーションのスライドへ変換し、新しい PPTX を出力します。"),
  "document.ocr": h("從圖片或掃描 PDF 辨識文字，可輸出純文字或可搜尋 PDF。適合沒有文字層的掃描文件，所有辨識都在本機。", "Recognize text in images or scanned PDFs and output text or a searchable PDF. Use it for scans without a text layer; recognition stays local.", "画像やスキャン PDF の文字を認識し、テキストまたは検索可能 PDF を出力します。認識処理はすべてローカルです。"),
  "document.html_to_image": h("把 HTML 頁面完整截成 PNG 或 JPG。適合保存網頁設計或長頁預覽，輸出是新圖片。", "Capture an HTML page as PNG or JPG for design snapshots or long-page previews. You get a new image.", "HTML ページを PNG または JPG としてキャプチャします。デザイン保存や長いページのプレビュー画像を出力します。"),
  "document.markdown": h("把 Markdown 轉成可分享的 HTML 或 PDF。適合筆記、說明文件和報告，輸出所選文件格式。", "Convert Markdown notes, documentation or reports to shareable HTML or PDF. You get the selected document format.", "Markdown のメモ、文書、レポートを共有しやすい HTML または PDF に変換します。"),
  "subtitle.convert": h("在 SRT、VTT、ASS 之間轉換字幕並保留時間碼。輸出是所選格式的新字幕。", "Convert subtitle cues between SRT, VTT and ASS while preserving timing. You get a new subtitle file.", "字幕のタイミングを保ったまま SRT、VTT、ASS を相互変換し、新しい字幕を出力します。"),
  "subtitle.qc": h("檢查字幕重疊、空字幕、錯誤時間碼和閱讀速度，適合影片正式輸出前快速檢查一次。結果是清楚的問題清單。", "Check overlaps, empty captions, invalid timing and reading speed before final delivery. You get a clear issue list.", "字幕の重なり、空字幕、不正な時刻、読速度を本番出力前に確認し、問題一覧を表示します。"),
  "subtitle.shift": h("把全部字幕統一提前或延後。適合聲畫固定差一段時間時，輸出是校正後的新字幕。", "Move every caption earlier or later when subtitles have a constant sync offset. You get a corrected subtitle file.", "字幕全体を一定時間早めたり遅らせたりして同期を直し、修正版字幕を出力します。"),
  "subtitle.fps": h("在不同影片幀率之間重新換算字幕時間。適合 23.976、25、29.97 fps 版本互轉，輸出是重新計時的字幕。", "Retime captions between video frame rates such as 23.976, 25 and 29.97 fps. You get a newly timed subtitle file.", "23.976、25、29.97 fps など異なるフレームレート間で字幕時刻を換算し、新しい字幕を出力します。"),
  "subtitle.reflow": h("把過長字幕行拆開或重新合併，而不改變時間碼。輸出是更易讀的新字幕。", "Split or recombine long caption lines without changing timing. The result is a more readable subtitle file.", "時刻を変えずに長い字幕行を分割・再結合し、読みやすい新しい字幕を出力します。"),
  "subtitle.burn": h("把字幕永久畫進影片，任何播放器都能看到。輸出是一條含硬字幕的新影片。", "Render subtitles permanently into a video so every player can display them. You get a new video with burned-in captions.", "字幕を動画へ永久に焼き込み、どのプレーヤーでも表示できる新しい動画を出力します。"),
  "subtitle.merge": h("合併多份字幕並按時間排序。適合分段字幕，輸出是一份新字幕。", "Combine multiple subtitle files and sort cues by time. Use it for segmented captions and get one new subtitle file.", "複数字幕を結合して時刻順に並べ、1つの新しい字幕ファイルを出力します。"),
  "subtitle.split": h("按字幕項目或時間點拆開字幕。輸出是分段的新字幕檔。", "Split subtitles by cue number or timestamp. The output is a set of new subtitle parts.", "字幕をキュー番号または時刻で分割し、複数の新しい字幕ファイルを出力します。"),
  "subtitle.fix_encoding": h("修復亂碼並轉成乾淨 UTF-8。適合舊字幕或來源不明的文字編碼，輸出是新字幕。", "Repair garbled legacy text and write clean UTF-8 subtitles. You get a new, readable subtitle file.", "古い字幕などの文字化けを修復し、読みやすい UTF-8 字幕を新規出力します。"),
  "subtitle.opencc": h("在繁體、簡體及地區用字之間轉換中文字幕。輸出是所選字形的新字幕。", "Convert Chinese subtitles between Traditional, Simplified and regional profiles. You get a new subtitle in the selected profile.", "中国語字幕を繁体字、簡体字、地域別表記へ変換し、選択した表記の新しい字幕を出力します。"),
  "download.media": h("分析你有權下載的公開連結，並選擇影片、音訊或字幕儲存。輸出會直接保存在本機。", "Analyze a public link you are allowed to download, then choose video, audio or subtitles to save locally.", "ダウンロード権限のある公開リンクを解析し、動画・音声・字幕を選んでローカル保存します。"),
  "workflow.recipes": h("把常用的多步處理儲存成配方，之後可一鍵重用。輸出依配方步驟產生，全程在本機。", "Save common multi-step processing as a reusable Recipe. Run it again with one action and receive the outputs defined by its steps.", "よく使う複数処理をレシピとして保存し、次回から1操作で再利用できます。各ステップの出力をローカル作成します。"),
  "workflow.watch": h("監看指定資料夾，新檔案出現時自動執行已儲存配方。只在應用程式開啟且規則啟用時運作。", "Watch a folder and run a saved Recipe when new files appear. It works only while the app is open and the rule is enabled.", "指定フォルダーへ新しいファイルが入ると保存済みレシピを実行します。アプリ起動中かつルール有効時だけ動作します。"),
  "design.social_resize": h("把圖片輸出成常見社交平台尺寸。適合快速準備貼文素材，輸出是平台尺寸的新圖片。", "Export images at common social platform dimensions. Use it to prepare posts and get new platform-sized images.", "画像を主要 SNS のサイズで書き出します。投稿用の新しい画像を作成します。"),
  "design.safe_area": h("顯示社交平台介面可能遮住內容的位置。適合放置標題和人物，輸出是安全區參考圖。", "Preview where social app controls may cover content. Use it to place titles and faces safely and export a guide image.", "SNS の操作 UI が重なる可能性のある範囲を表示し、文字や人物配置用のガイド画像を出力します。"),
  "design.color_picker": h("選擇顏色並複製 HEX、RGB、HSL 數值。適合設計和前端工作，結果可直接貼到其他軟件。", "Pick a color and copy HEX, RGB or HSL values for design and frontend work. The result is ready to paste elsewhere.", "色を選び、HEX、RGB、HSL をコピーします。デザインやフロントエンド作業へそのまま貼り付けられます。"),
  "design.palette": h("從圖片擷取主要顏色。適合建立配色參考，結果可複製或匯出。", "Extract dominant colors from an image to build a palette reference. The colors can be copied or exported.", "画像から主要色を抽出して配色パレットを作ります。色はコピーまたは書き出しできます。"),
  "design.svg_optimize": h("清理 SVG 中安全移除的註解和多餘空白。輸出是結構較乾淨的新 SVG。", "Remove safe comments and redundant whitespace from SVG files. You get a cleaner new SVG.", "SVG の安全に削除できるコメントや余分な空白を整理し、きれいな新しい SVG を出力します。"),
  "web.image_optimizer": h("把網站圖片限制在合理寬度並轉成 WebP。輸出是較輕量的網站圖片。", "Limit a website image to a practical width and convert it to WebP. You get a lighter web-ready image.", "ウェブ画像を適切な幅に制限して WebP 化し、軽量な新しい画像を出力します。"),
  "web.alt": h("檢查網頁圖片是否缺少或使用空白 ALT 文字。結果是可修正的清單，不會改動網站。", "Audit a webpage for missing or empty image ALT text. You get a fix list and the site is not changed.", "ウェブページの画像に ALT がない、または空かを確認します。修正一覧を表示し、サイトは変更しません。"),
  "web.sitemap": h("檢查 Sitemap 內容與網址狀態。適合網站上線或 SEO 維護，結果是問題清單。", "Validate sitemap entries and URL status for launches or SEO maintenance. You get a list of issues.", "サイトマップ項目と URL 状態を検証し、公開前や SEO 保守向けの問題一覧を表示します。"),
  "web.broken": h("以有範圍限制的方式檢查失效連結。結果是狀態碼和問題網址清單，不會修改網站。", "Run a bounded check for broken links. You get status codes and problem URLs without changing the site.", "範囲を限定してリンク切れを確認し、状態コードと問題 URL の一覧を表示します。サイトは変更しません。"),
};

export const optionHelp: Record<string, LocalHelp> = {
  "visual-fidelity": h("優先保持原本版面外觀，適合不希望 PDF 或 HTML 轉換後走樣的情況。", "Prioritizes the original page appearance when you do not want PDF or HTML conversion to shift the layout.", "PDF や HTML 変換後の崩れを避けたい場合に、元の見た目を優先します。"),
  "editable-best-effort": h("嘗試把文字和基本元素重新做成可修改內容，但複雜表格、字體及特效可能仍要手動整理。", "Attempts to rebuild text and basic elements as editable content; complex tables, fonts and effects may still need manual cleanup.", "文字と基本要素を編集可能に再構成しますが、複雑な表、フォント、効果は手直しが必要な場合があります。"),
  fit: h("完整保留原圖，畫面比例不同時可能留邊。", "Keeps the complete image; different aspect ratios may leave borders.", "画像全体を残します。比率が異なる場合は余白ができます。"),
  fill: h("填滿整個畫面，但邊緣可能會被裁走。", "Fills the whole frame, but edges may be cropped.", "画面全体を埋めますが、端が切れる場合があります。"),
  "blur-background": h("保留完整相片，再用模糊背景填滿多出的空間。", "Keeps the full photo and fills extra space with a blurred background.", "写真全体を残し、余った部分をぼかし背景で埋めます。"),
  hevc: h("同等畫質下通常比 H.264 更省容量，但較舊裝置的兼容性可能較低。", "Usually smaller than H.264 at similar quality, but older devices may be less compatible.", "同等画質なら通常 H.264 より小さくなりますが、古い機器では互換性が低い場合があります。"),
  "hdr-sdr": h("把 HDR 影片轉成一般螢幕較容易正確顯示的版本。", "Converts HDR video into a version that standard displays can show more reliably.", "HDR 動画を一般的な画面で正しく表示しやすい SDR へ変換します。"),
  "hardware-acceleration": h("自動模式會按工作分配 NVIDIA、Intel 顯示核心及 CPU。例如 NVIDIA 負責最終編碼，Intel 可同時協助解碼或其他工作，不需要你手動選擇。", "AUTO assigns NVIDIA, Intel graphics and CPU by workload. For example, NVIDIA can handle final encoding while Intel assists decoding or another job, without manual selection.", "AUTO は作業内容に応じて NVIDIA、Intel グラフィックス、CPU を割り当てます。例えば NVIDIA が最終エンコードを行い、Intel がデコードや別の処理を同時に支援するため、手動選択は不要です。"),
  ocr: h("OCR 會在本機辨識圖片或掃描 PDF 中的文字，不會上傳文件。", "OCR recognizes text in images or scanned PDFs locally; documents are not uploaded.", "OCR は画像やスキャン PDF の文字をローカル認識し、文書をアップロードしません。"),
  "searchable-pdf": h("保留掃描頁面外觀，並加入可搜尋和選取的隱藏文字層。", "Keeps the scanned page appearance and adds a hidden text layer that can be searched and selected.", "スキャンページの見た目を保ち、検索・選択できる非表示テキスト層を追加します。"),
  "subtitle-qc": h("檢查重疊、空字幕、錯誤時間碼、過長行和閱讀速度，不會自動破壞原字幕。", "Checks overlaps, empty cues, invalid timing, long lines and reading speed without altering the original subtitle.", "重なり、空字幕、不正時刻、長文、読速度を確認し、元字幕は変更しません。"),
  recipes: h("配方會把多個常用步驟儲存在本機，之後可對新檔案重複執行。", "Recipes save common multi-step workflows locally so they can be reused on new files.", "レシピは複数の処理手順をローカル保存し、新しいファイルで再利用できます。"),
  "watch-folder": h("應用程式開啟時監看資料夾，並對新檔案執行指定配方；規則預設停用。", "Watches a folder while the app is open and runs a chosen Recipe on new files; rules start disabled.", "アプリ起動中にフォルダーを監視し、新規ファイルへ指定レシピを実行します。ルールは初期状態で無効です。"),
  "smart-style": h("風格只影響 Auto Edit 選段與節奏：AUTO 平衡、ENERGETIC 更快、CINEMATIC 較舒展、MEMORIES 較柔和。", "Style guides Auto Edit pacing and selections: AUTO is balanced, ENERGETIC is faster, CINEMATIC breathes more and MEMORIES is gentler.", "スタイルは Auto Edit の選択とテンポに反映されます。AUTO は均衡、ENERGETIC は速め、CINEMATIC はゆったり、MEMORIES は穏やかです。"),
  "privacy-clean": h("清理 GPS、裝置和其他私人 Metadata，並建立新副本；原始檔不會被覆寫。", "Removes GPS, device and other private metadata into a new copy; the original is not overwritten.", "GPS、機器情報などの個人メタデータを新しいコピーから削除し、元ファイルは上書きしません。"),
  "pdf-pptx-modes": h("視覺保真最接近原頁；可編輯模式嘗試重建文字和基本元素。", "Visual Fidelity stays closest to each page; Editable mode attempts to rebuild text and basic elements.", "見た目優先は元ページに最も近く、編集可能モードは文字と基本要素の再構成を試みます。"),
  "html-pptx-modes": h("每個 HTML 區段會成為投影片；複雜網頁特效未必能變成可編輯元素。", "Each HTML section becomes a slide; complex web effects may not become editable elements.", "HTML の各セクションがスライドになり、複雑なウェブ効果は編集可能要素にならない場合があります。"),
  codec: h("H.264 相容性最好；HEVC 容量通常較小；AV1 壓縮效率高但較慢且裝置支援較少。", "H.264 is most compatible; HEVC is usually smaller; AV1 is efficient but slower and less widely supported.", "H.264 は最も互換性が高く、HEVC は通常小さく、AV1 は高効率ですが遅く対応機器も少なめです。"),
  "smart-remux": h("來源串流與目標容器相容時，直接重新封裝，不重新壓縮，所以速度快且不損畫質。", "When source streams already fit the target container, they are remuxed without recompression for fast, lossless conversion.", "元ストリームが出力コンテナと互換なら再圧縮せずリマックスし、高速かつ無劣化で変換します。"),
  "auto-ducking": h("偵測到原片聲音時自動降低背景音樂，讓說話更清楚；整個處理留在本機。", "Automatically lowers background music while useful original clip audio is active, keeping speech clearer entirely locally.", "元動画の音声が有効な間だけBGMを自動で下げ、会話を聞きやすくします。処理はすべてローカルです。"),
  "preview-proxy": h("用較輕量的暫存預覽檔保持 4K、HEVC 或長影片操作順暢；最終匯出仍使用原始媒體。", "Uses disposable lightweight previews for responsive 4K, HEVC or long-footage editing; final export always uses the originals.", "4K・HEVC・長尺素材には軽量な一時プレビューを使い、最終書き出しは必ず元メディアを使用します。"),
  "project-save": h("專案檔只保存剪輯設定和來源位置，不會預設複製大型媒體。移動檔案後可使用 Relink。", "A project stores edit settings and source references instead of copying large media by default. Use Relink if sources move.", "プロジェクトは編集設定と参照先を保存し、大容量素材は通常コピーしません。移動後は Relink を使えます。"),
};

export const contextHelp: Record<string, LocalHelp> = {
  "convert-detected": h("我已按實際串流辨認媒體，而不是只看副檔名。現在只會顯示這批檔案真正可用的輸出。", "I identified the media from its real streams, not just its extension. Only outputs that this batch can actually create are now shown.", "拡張子だけでなく実ストリームから判定しました。このバッチで実際に作成できる出力だけを表示します。"),
  "convert-recommended": h("推薦格式會優先兼容性和常見用途；需要更小檔案或無損封存時可改選其他預設。", "The recommendation favors compatibility and common use. Choose another preset when size, web delivery or lossless archiving matters more.", "おすすめは互換性と一般用途を優先します。容量、ウェブ、ロスレス保存を重視する場合は別プリセットを選べます。"),
  "edit-manual": h("手動專案從空白時間軸開始。把媒體加入素材箱，再拖入或加入視覺軌即可。", "A Manual Project starts with an empty timeline. Import media into the bin, then add it to the Visual Track.", "手動プロジェクトは空のタイムラインから開始します。素材をメディアビンへ読み込み、ビジュアルトラックへ追加します。"),
  "edit-auto": h("Auto Edit 會先建立可編輯初剪；完成後和手動專案使用完全相同的畫面、文字及音樂軌。", "Auto Edit creates an editable first cut, then uses exactly the same Visual, Text and Music tracks as a manual project.", "Auto Edit は編集可能な初稿を作り、その後は手動プロジェクトと同じ映像・テキスト・音楽トラックを使います。"),
  "edit-split": h("在播放頭位置把目前影片分成兩段，兩段仍參照同一個原始檔。", "Split the selected video at the playhead. Both new clips still reference the same original file.", "再生ヘッド位置で選択動画を2分割します。両方とも同じ元ファイルを参照します。"),
  "edit-text-track": h("文字軌可放多段標題或字幕。拖動預覽中的文字改位置，拖動時間軸文字塊改出現時間。", "The Text Track holds multiple titles or overlays. Drag text in the preview to position it, and drag its timeline block to change timing.", "テキストトラックには複数のタイトルや字幕を置けます。プレビューで位置、タイムラインで表示時間をドラッグ調整します。"),
  "edit-text-move": h("直接拖動預覽中的文字即可自由放置，不需要輸入 X／Y 座標。", "Drag text directly in the preview for free placement; no X/Y coordinates are required.", "プレビュー内の文字を直接ドラッグして自由配置できます。X/Y 座標入力は不要です。"),
  "edit-music-track": h("音樂軌可調整音量、起點及淡入淡出；Auto Ducking 會在原片聲音出現時降低背景音樂。", "Adjust Music Track volume, trim start and fades. Auto Ducking lowers the bed while original clip audio is active.", "音楽トラックの音量、開始位置、フェードを調整できます。Auto Ducking は元動画音声中にBGMを下げます。"),
  "edit-relink": h("來源檔案移動後，選擇它的新位置即可修復專案，不會失去其他剪輯設定。", "If a source moved, choose its new location to repair the project without losing other edit settings.", "素材を移動した場合は新しい場所を選ぶだけで、他の編集設定を失わず修復できます。"),
  "montage-ready": h("我已按音樂節奏和素材品質排好初稿。先播放看看，只修改你不滿意的片段就可以。", "I arranged a first draft from the music rhythm and media quality. Play it first, then change only the clips you dislike.", "音楽のリズムと素材品質で初稿を作りました。まず再生し、気になるクリップだけ直してください。"),
  "montage-trim": h("拖動左右兩邊選擇要保留的範圍，不需要輸入時間數字。", "Drag the left and right handles to choose what to keep; you do not need to type time values.", "左右のハンドルをドラッグして残す範囲を選びます。時刻入力は不要です。"),
  "montage-another": h("我會從同一條影片中換另一個建議片段。", "I will switch to another suggested moment from the same video.", "同じ動画から別のおすすめ場面へ切り替えます。"),
  "montage-lock": h("鎖定後，REMIX 時這個片段會保持不變。", "Once locked, this clip stays unchanged during REMIX.", "ロックすると、REMIX でもこのクリップは変更されません。"),
  "montage-remix": h("保留鎖定內容，再重新安排其他片段。", "Keep locked content and rearrange the other clips.", "ロックした内容を残し、他のクリップを再構成します。"),
  "montage-speed": h("調整這段影片的播放速度，不會影響其他片段。", "Adjust this clip's playback speed without affecting other clips.", "このクリップだけ再生速度を変更し、他のクリップには影響しません。"),
  "montage-motion": h("為靜態相片加入輕微推近或平移，令相片在影片中自然一點。", "Add a subtle zoom or pan so a still photo feels more natural in the video.", "静止画に穏やかなズームやパンを加え、動画内で自然に見せます。"),
};

export function helpText(language: string, message: LocalHelp) {
  const locale = normalizeLocale(language);
  return locale === "zh-TW" ? message.zh : locale === "ja" ? message.ja : message.en;
}

const previewedTools = new Set<string>();
export function dispatchPixieHelp(detail: PixieHelpDetail) {
  window.dispatchEvent(new CustomEvent<PixieHelpDetail>("pixie-help", { detail }));
}
export function previewToolHelp(toolId: string) {
  if (previewedTools.has(toolId)) return;
  previewedTools.add(toolId);
  dispatchPixieHelp({ toolId, priority: "tool", duration: 7000, label: toolId.split(".").pop()?.replace(/_/g, " ").toUpperCase() });
}
export function explainOption(optionId: string, label?: string) {
  dispatchPixieHelp({ optionId, priority: "context", duration: 8500, label: label || "OPTION HELP", image: "thinking" });
}
export function explainContext(contextId: string, label?: string) {
  dispatchPixieHelp({ contextId, priority: "context", duration: 7000, label, image: "workflow" });
}
