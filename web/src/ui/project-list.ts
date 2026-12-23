// The list of projects: each row opens the detail and has its own Save button.

import type { Project } from "../contract";
import { formatCostShort, formatDate, formatPlace, wholeSentence } from "../logic/format";
import { button, el } from "./dom";

export interface ListHandlers {
  onOpen(id: string): void;
  onToggleSave(id: string): void;
}

export interface ListView {
  savedIds: ReadonlySet<string>;
  selectedId: string | null;
}

interface Row {
  item: HTMLLIElement;
  open: HTMLButtonElement;
  save: HTMLButtonElement;
  project: Project;
}

export function createProjectList(host: HTMLElement, handlers: ListHandlers) {
  const rows = new Map<string, Row>();
  let shown = "";

  function createRow(project: Project): Row {
    const open = button("", () => handlers.onOpen(project.id), { class: "row-open" });
    const sentence = wholeSentence(project.title, project.description);
    open.replaceChildren(
      el("span", { class: sentence ? "row-title sentence" : "row-title" }, sentence ?? project.title),
      el("strong", { class: "row-cost" }, formatCostShort(project.cost_usd)),
      el(
        "span",
        { class: "row-who" },
        [project.facility, formatPlace(project.city, project.county)]
          .filter(Boolean)
          .join(", "),
      ),
      el("span", { class: "row-stage" }, project.stage_label),
      el("span", { class: "row-date" }, `Filed ${formatDate(project.received_on)}`),
    );
    const save = button("Save", () => handlers.onToggleSave(project.id), {
      class: "save row-save",
    });
    const item = el("li", { class: "row", "data-id": project.id }, open, save);
    return { item, open, save, project };
  }

  return {
    /** Forgets old rows when a new data file arrives. */
    reset() {
      rows.clear();
      shown = "";
      host.replaceChildren();
    },

    render(projects: readonly Project[], view: ListView) {
      const visible = projects.map((project) => {
        let row = rows.get(project.id);
        if (!row) rows.set(project.id, (row = createRow(project)));
        const saved = view.savedIds.has(project.id);
        row.save.textContent = saved ? "Saved" : "Save";
        row.save.setAttribute("aria-pressed", String(saved));
        row.save.setAttribute(
          "aria-label",
          `${saved ? "Saved" : "Save"}: ${project.title}, ${project.facility}`,
        );
        const selected = view.selectedId === project.id;
        row.item.classList.toggle("selected", selected);
        if (selected) row.open.setAttribute("aria-current", "true");
        else row.open.removeAttribute("aria-current");
        return row.item;
      });
      // Moving a row drops its focus, so leave them alone unless they changed.
      const order = JSON.stringify(projects.map((p) => p.id));
      if (order !== shown) {
        host.replaceChildren(...visible);
        shown = order;
      }
    },

    /** The button that opens a project, for giving focus back to it. */
    openButton(id: string): HTMLButtonElement | null {
      const row = rows.get(id);
      return row?.item.isConnected ? row.open : null;
    },
  };
}
