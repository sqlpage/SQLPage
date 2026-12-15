import { add_init_fn, select_all } from "./init.ts";

// Some HTTP origins only support copying the current selection. Keep the
// selected control inside the card so a modal's focus trap doesn't steal it.
function copySelection(text: string, button: HTMLButtonElement): boolean {
  const field = document.createElement("textarea");
  field.className = "visually-hidden";
  field.readOnly = true;
  field.value = text;
  button.after(field);
  try {
    field.focus({ preventScroll: true });
    field.select();
    return document.execCommand("copy");
  } catch {
    return false;
  } finally {
    field.remove();
    button.focus({ preventScroll: true });
  }
}

async function copyReport(text: string, button: HTMLButtonElement) {
  if (navigator.clipboard?.writeText) {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      // The document may have selection access only.
    }
  }
  return copySelection(text, button);
}

add_init_fn((root) => {
  for (const actions of select_all(
    root,
    "[data-report-actions]",
    HTMLElement,
  )) {
    const button = actions.querySelector("button");
    const download = actions.querySelector("a");
    const label = button?.querySelector("[data-copy-label]");
    const copyIcon = button?.querySelector<HTMLElement>("[data-copy-icon]");
    const check = button?.querySelector<HTMLElement>("[data-copied-icon]");
    if (!button || !download || !label || !copyIcon || !check || !button.hidden)
      continue;
    button.hidden = false;
    download.hidden = true;
    let reset: number | undefined;
    button.addEventListener("click", async () => {
      window.clearTimeout(reset);
      label.textContent = "Copying…";
      download.hidden = false;
      const text = decodeURIComponent(
        download.href.slice(download.href.indexOf(",") + 1),
      );
      const copied = await copyReport(text, button);
      label.textContent = copied ? "Copied" : "Copy failed";
      check.hidden = !copied;
      copyIcon.hidden = copied;
      download.hidden = copied;
      if (copied) {
        reset = window.setTimeout(() => {
          label.textContent = "Copy report";
          check.hidden = true;
          copyIcon.hidden = false;
        }, 3000);
      }
    });
  }
});
