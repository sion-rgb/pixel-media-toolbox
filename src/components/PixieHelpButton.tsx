import { explainOption } from "../data/pixieHelp";

export function PixieHelpButton({ optionId, label }: { optionId: string; label?: string }) {
  return (
    <button
      type="button"
      className="pixie-help-button"
      aria-label={`PIXIE help: ${label || optionId}`}
      title={`PIXIE · ${label || optionId}`}
      onClick={(event) => {
        event.preventDefault();
        event.stopPropagation();
        explainOption(optionId, label);
      }}
    >
      ?
    </button>
  );
}
