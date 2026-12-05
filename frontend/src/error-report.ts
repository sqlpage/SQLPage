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

// Capture handles clicks inside components that stop propagation, including
// cards inserted after initialization by a streaming or embedded SQL page.
document.addEventListener(
  "click",
  async (event) => {
    const button =
      event.target instanceof Element &&
      event.target.closest("[data-copy-error]");
    if (!(button instanceof HTMLButtonElement)) return;
    const card = button.closest("[data-sqlpage-error]");
    const report = card?.querySelector<HTMLTemplateElement>(
      "template[data-error-report]",
    );
    const status = card?.querySelector("[role=status]");
    if (!report || !status) return;
    const text = report.content.textContent;
    status.textContent =
      text && (await copyReport(text, button))
        ? "Copied"
        : "Clipboard unavailable";
  },
  { capture: true },
);
