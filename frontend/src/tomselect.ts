import TomSelect from "tom-select/popular";
import { add_init_fn, type InitRoot, select_all } from "./init.ts";

function sqlpage_select_dropdown(root: InitRoot) {
  const selects = select_all(
    root,
    "[data-pre-init=select-dropdown]",
    HTMLSelectElement,
  );
  for (const s of selects) {
    try {
      sqlpage_select_dropdown_individual(s);
    } catch (e) {
      console.error(e);
    }
  }
}

let create_option_count = 0;

function sqlpage_select_dropdown_individual(s: HTMLSelectElement) {
  s.removeAttribute("data-pre-init");
  // See: https://github.com/orchidjs/tom-select/issues/716
  // By default, TomSelect will not retain the focus if s is already focused
  // This is a workaround to fix that
  const is_focused = s === document.activeElement;

  const create_text = s.dataset.create_new_text ?? "Add";
  const no_results_text = s.dataset.no_results_text ?? "No results found";
  // Tom Select gives role="option" and an id only to regular options. Without
  // them, screen readers do not announce the row that creates a new value when
  // it is the active option, because aria-activedescendant has nothing to name.
  create_option_count += 1;
  const create_id = `${s.id || "sqlpage-select"}-create-${create_option_count}`;

  const tom = new TomSelect(s, {
    load: sqlpage_load_options_source(s.dataset.options_source),
    valueField: "value",
    labelField: "label",
    searchField: ["label"],
    create: !!s.dataset.create_new,
    maxOptions: null,
    closeAfterSelect: !s.multiple,
    clearAfterSelect: true,
    render: {
      option_create: (
        data: { input: string },
        html: (text: string) => string,
      ) =>
        `<div class="create" role="option" id="${html(create_id)}">${html(create_text)} <strong>${html(data.input)}</strong>&hellip;</div>`,
      no_results: (_data: unknown, html: (text: string) => string) =>
        `<div class="no-results">${html(no_results_text)}</div>`,
    },
  });
  if (is_focused) tom.focus();
  s.form?.addEventListener("reset", async () => {
    // The reset event is fired before the form is reset, so we need to wait for the next event loop
    await new Promise((resolve) => setTimeout(resolve, 0));
    // Sync the options with the new reset value
    tom.sync();
    // Wait for the options to be updated
    await new Promise((resolve) => setTimeout(resolve, 0));
    // "sync" also focuses the input, so we need to blur it to remove the focus
    tom.blur();
    tom.close();
  });
}

function sqlpage_load_options_source(options_source: string | undefined) {
  if (!options_source) return;
  return async (query: string, callback: (options: unknown[]) => void) => {
    const err = (label: string) => callback([{ label, value: "" }]);
    const options_url = new URL(options_source, document.baseURI);
    options_url.searchParams.set("search", query);
    const resp = await fetch(options_url);
    if (!resp.ok) {
      return err(
        `Error loading options from "${options_source}": ${resp.status} ${resp.statusText}`,
      );
    }
    const resp_type = resp.headers.get("content-type");
    if (resp_type !== "application/json") {
      return err(
        `Invalid response type: ${resp_type} from "${options_source}". Make sure to use the 'json' component in the SQL file that generates the options.`,
      );
    }
    const results = await resp.json();
    if (!Array.isArray(results)) {
      return err(
        `Invalid response from "${options_source}". The response must be an array of objects with a 'label' and a 'value' property.`,
      );
    }
    if (results.length === 1 && results[0].error) {
      return err(results[0].error);
    }
    if (results.length > 0) {
      const keys = Object.keys(results[0]);
      if (
        keys.length !== 2 ||
        !keys.includes("label") ||
        !keys.includes("value")
      ) {
        return err(
          `Invalid response from "${options_source}". The response must be an array of objects with a 'label' and a 'value' property. Got: ${JSON.stringify(results[0])} in the first object instead.`,
        );
      }
    }
    callback(results);
  };
}
add_init_fn(sqlpage_select_dropdown);
