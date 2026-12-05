// Event delegation also handles errors appended to a streamed or embedded page.
document.addEventListener("click", async (event) => {
  const button =
    event.target instanceof Element &&
    event.target.closest("button[data-copy-error]");
  if (!button) return;
  const card = button.closest("[data-sqlpage-error]");
  const report = card?.querySelector<HTMLTemplateElement>(
    "template[data-error-report]",
  );
  const status = card?.querySelector("[role=status]");
  if (!report || !status) return;
  const text = report.content.textContent ?? "";
  try {
    await navigator.clipboard.writeText(text);
    status.textContent = "Copied";
  } catch {
    // HTTP development servers may have only the synchronous clipboard API.
    let copied = false;
    const onCopy = (e: ClipboardEvent) => {
      if (!e.clipboardData) return;
      e.clipboardData.setData("text/plain", text);
      e.preventDefault();
      copied = true;
    };
    document.addEventListener("copy", onCopy);
    try {
      document.execCommand("copy");
    } catch {
      copied = false;
    } finally {
      document.removeEventListener("copy", onCopy);
      status.textContent = copied ? "Copied" : "Clipboard unavailable";
    }
  }
});
