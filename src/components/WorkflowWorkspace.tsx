import { useEffect, useState } from "react";
import {
  chooseFolder,
  listWatchFiles,
  suggestOutput,
} from "../services/bridge";
import {
  builtInRecipes,
  loadRecipes,
  recipeActions,
  recipeOutput,
  saveRecipes,
} from "../data/recipes";
import type {
  AppSettings,
  Recipe,
  ToolDefinition,
  WatchFolderRule,
} from "../types";
import type { EnqueueSpec } from "../hooks/useQueue";
import { DropZone } from "./DropZone";
import { fileName } from "../utils/format";
import { localized, t, toolDescription, toolTitle } from "../i18n";
import { PixieHelpButton } from "./PixieHelpButton";

type Props = {
  tool: ToolDefinition;
  files: string[];
  onFiles: (paths: string[]) => void;
  settings: AppSettings;
  enqueue: (spec: EnqueueSpec) => Promise<unknown>;
  onBack: () => void;
};
export function WorkflowWorkspace({
  tool,
  files,
  onFiles,
  settings,
  enqueue,
  onBack,
}: Props) {
  const l = (zh: string, en: string, ja: string) =>
    localized(settings.language, zh, en, ja);
  const [recipes, setRecipes] = useState<Recipe[]>(loadRecipes);
  const [selected, setSelected] = useState(recipes[0]?.id || "");
  const [rules, setRules] = useState<WatchFolderRule[]>(() => {
    try {
      return JSON.parse(localStorage.getItem("pmt-watch-v1") || "[]");
    } catch {
      return [];
    }
  });
  const [message, setMessage] = useState("");
  const recipe = recipes.find((item) => item.id === selected) || recipes[0];
  useEffect(() => saveRecipes(recipes), [recipes]);
  useEffect(
    () => localStorage.setItem("pmt-watch-v1", JSON.stringify(rules)),
    [rules],
  );
  const run = async (targets = files, chosen = recipe) => {
    if (!chosen || !targets.length) return;
    for (const original of targets) {
      let input = original;
      for (const item of chosen.steps) {
        const [suffix, extension] = recipeOutput(item.action, input);
        const output = await suggestOutput(
          input,
          suffix,
          extension,
          settings.outputFolder,
        );
        await enqueue({
          action: item.action,
          title: `${chosen.name} · ${item.label}`,
          inputs: [input],
          options: item.options,
          suffix,
          extension,
          group: true,
          explicitOutput: output,
        });
        input = output;
      }
    }
    setMessage(
      l(
        "配方已加入佇列，步驟會依序執行。",
        "Recipe queued. Steps will run in order.",
        "レシピをキューに追加しました。順番に実行します。",
      ),
    );
  };
  useEffect(() => {
    if (tool.id !== "workflow.watch") return;
    const timer = setInterval(() => {
      void (async () => {
        for (const rule of rules.filter((item) => item.enabled)) {
          try {
            const current = await listWatchFiles(rule.folder);
            const fresh = current.filter(
              (path) => !rule.processed.includes(path),
            );
            if (fresh.length) {
              const chosen = recipes.find((item) => item.id === rule.recipeId);
              if (chosen) await run(fresh, chosen);
              setRules((all) =>
                all.map((item) =>
                  item.id === rule.id
                    ? { ...item, processed: [...item.processed, ...fresh] }
                    : item,
                ),
              );
            }
          } catch {}
        }
      })();
    }, 5000);
    return () => clearInterval(timer);
  }, [tool.id, rules, recipes]);
  const create = () => {
    const next: Recipe = {
      id: crypto.randomUUID(),
      name: l("我的配方", "My Recipe", "マイレシピ"),
      steps: [
        {
          id: crypto.randomUUID(),
          action: "image.resize",
          label: "Resize",
          options: { width: 1920, height: 1080 },
        },
      ],
    };
    setRecipes((all) => [...all, next]);
    setSelected(next.id);
  };
  const update = (value: Partial<Recipe>) =>
    setRecipes((all) =>
      all.map((item) => (item.id === recipe.id ? { ...item, ...value } : item)),
    );
  const duplicate = () => {
    if (!recipe) return;
    const next = {
      ...recipe,
      id: crypto.randomUUID(),
      name: `${recipe.name} Copy`,
      builtIn: false,
      steps: recipe.steps.map((item) => ({ ...item, id: crypto.randomUUID() })),
    };
    setRecipes((all) => [...all, next]);
    setSelected(next.id);
  };
  const remove = () => {
    if (!recipe || recipe.builtIn) return;
    setRecipes((all) => all.filter((item) => item.id !== recipe.id));
    setSelected(builtInRecipes[0].id);
  };
  const addWatch = async () => {
    const folder = await chooseFolder();
    if (folder && recipe)
      setRules((all) => [
        ...all,
        {
          id: crypto.randomUUID(),
          folder,
          recipeId: recipe.id,
          enabled: false,
          processed: [],
        },
      ]);
  };
  return (
    <div className="page workspace-page workflow-workspace">
      <button className="back-button" onClick={onBack}>
        ← {t(settings.language, "common.back")}
      </button>
      <header className="workspace-header">
        <span className="tool-icon large">◇</span>
        <div>
          <div className="eyebrow">
            <span />
            {l("拖入 → 配方 → 開始", "DROP → RECIPE → START", "ドロップ → レシピ → 開始")}
          </div>
          <h1>{toolTitle(settings.language, tool.id, tool.title)}</h1>
          <p>{toolDescription(settings.language, tool.id, tool.description)}</p>
        </div>
      </header>
      {tool.id === "workflow.recipes" ? (
        <div className="recipe-layout">
          <aside className="recipe-list">
            <div className="workflow-help-row"><span>{l("可重用本機流程", "REUSABLE LOCAL FLOW", "再利用できるローカル処理")}</span><PixieHelpButton optionId="recipes" label="RECIPES"/></div>
            <button className="pixel-button primary" onClick={create}>
              + {l("建立配方", "CREATE RECIPE", "レシピ作成")}
            </button>
            {recipes.map((item) => (
              <button
                key={item.id}
                className={selected === item.id ? "selected" : ""}
                onClick={() => setSelected(item.id)}
              >
                <strong>{item.name}</strong>
                <small>
                  {item.description || l(`${item.steps.length} 個步驟`, `${item.steps.length} steps`, `${item.steps.length} ステップ`)}
                </small>
                {item.builtIn && <span>{l("內建", "BUILT-IN", "内蔵")}</span>}
              </button>
            ))}
          </aside>
          <main className="recipe-editor">
            <header>
              <input
                value={recipe?.name || ""}
                disabled={recipe?.builtIn}
                onChange={(e) => update({ name: e.target.value })}
              />
              <div>
                <button onClick={duplicate}>
                  {t(settings.language, "common.duplicate")}
                </button>
                <button disabled={recipe?.builtIn} onClick={remove}>
                  {t(settings.language, "common.delete")}
                </button>
              </div>
            </header>
            <DropZone files={files} onFiles={onFiles} language={settings.language} />
            <div className="recipe-chain">
              {recipe?.steps.map((item, index) => (
                <article key={item.id}>
                  <b>{index + 1}</b>
                  <select
                    disabled={recipe.builtIn}
                    value={item.action}
                    onChange={(e) =>
                      update({
                        steps: recipe.steps.map((step) =>
                          step.id === item.id
                            ? {
                                ...step,
                                action: e.target.value,
                                label:
                                  e.target.value.split(".").pop() || "Step",
                              }
                            : step,
                        ),
                      })
                    }
                  >
                    {recipeActions.map((action) => (
                      <option key={action}>{action}</option>
                    ))}
                  </select>
                  <span>{item.label}</span>
                  {!recipe.builtIn && (
                    <button
                      onClick={() =>
                        update({
                          steps: recipe.steps.filter(
                            (step) => step.id !== item.id,
                          ),
                        })
                      }
                    >
                      ×
                    </button>
                  )}
                </article>
              ))}
              {!recipe?.builtIn && (
                <button
                  className="add-step"
                  onClick={() =>
                    update({
                      steps: [
                        ...recipe.steps,
                        {
                          id: crypto.randomUUID(),
                          action: "image.compress",
                          label: "Compress",
                          options: { quality: "balanced" },
                        },
                      ],
                    })
                  }
                >
                  + {l("加入步驟", "ADD STEP", "ステップ追加")}
                </button>
              )}
            </div>
            <button
              className="pixel-button primary start-button"
              disabled={!files.length}
              onClick={() => run()}
            >
              {l("執行配方", "RUN RECIPE", "レシピを実行")}
            </button>
            {message && <div className="notice success">{message}</div>}
          </main>
        </div>
      ) : (
        <div className="watch-panel">
          <div className="watch-intro">
            <span>◉</span>
            <h2>{l("監看資料夾", "WATCH FOLDER", "監視フォルダー")} <PixieHelpButton optionId="watch-folder" label="WATCH FOLDER"/></h2>
            <p>
              {l(
                "預設停用。只在 Pixel Media Toolbox 開啟時監看，並使用已儲存配方。",
                "Disabled by default. Watches only while Pixel Media Toolbox is open and uses saved Recipes.",
                "初期状態は無効です。アプリ起動中のみ保存済みレシピで監視します。",
              )}
            </p>
            <button className="pixel-button primary" onClick={addWatch}>
              + {l("加入監看資料夾", "ADD WATCH FOLDER", "監視フォルダー追加")}
            </button>
          </div>
          {rules.map((rule) => (
            <article key={rule.id}>
              <button
                role="switch"
                aria-checked={rule.enabled}
                className={`toggle ${rule.enabled ? "on" : ""}`}
                onClick={() =>
                  setRules((all) =>
                    all.map((item) =>
                      item.id === rule.id
                        ? { ...item, enabled: !item.enabled }
                        : item,
                    ),
                  )
                }
              >
                <i />
              </button>
              <div>
                <strong>{fileName(rule.folder)}</strong>
                <small>{rule.folder}</small>
              </div>
              <select
                value={rule.recipeId}
                onChange={(e) =>
                  setRules((all) =>
                    all.map((item) =>
                      item.id === rule.id
                        ? { ...item, recipeId: e.target.value }
                        : item,
                    ),
                  )
                }
              >
                {recipes.map((item) => (
                  <option key={item.id} value={item.id}>
                    {item.name}
                  </option>
                ))}
              </select>
              <span>
                {rule.enabled
                  ? t(settings.language, "common.processing")
                  : l("已停用", "OFF", "無効")}
              </span>
              <button
                onClick={() =>
                  setRules((all) => all.filter((item) => item.id !== rule.id))
                }
              >
                ×
              </button>
            </article>
          ))}
        </div>
      )}
    </div>
  );
}
