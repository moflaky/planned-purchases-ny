// Which project is being read, where its detail goes (the panel beside the map,
// or a full-screen dialog) and where focus returns afterwards.

import type { Project } from "./contract";
import { type DetailOptions, detailView } from "./ui/detail-view";
import { byId } from "./ui/dom";
import { keepingFocus } from "./ui/focus";

export interface DetailPage {
  project(id: string | null): Project | null;
  view(project: Project): Omit<DetailOptions, "close">;
  /** Whether the panel is on screen, so no dialog is needed. */
  docked(): boolean;
  wide(): boolean;
  redraw(): void;
  /** Called as a detail opens; the answer puts focus back where it was. */
  returnTo(id: string): () => void;
}

export function createDetail(page: DetailPage) {
  const dialog = byId<HTMLDialogElement>("detail-dialog");
  const body = byId("detail-body");
  const panel = byId("detail-panel");
  let selected: string | null = null;
  let giveBack: (() => void) | null = null;

  function fill(host: HTMLElement, project: Project, close: DetailOptions["close"]) {
    keepingFocus(host, () =>
      host.replaceChildren(...detailView(project, { ...page.view(project), close })),
    );
  }

  function drawDialog() {
    const project = page.project(selected);
    if (project) fill(body, project, { label: "Close", run: () => dialog.close() });
  }

  dialog.addEventListener("close", () => {
    // On a phone nothing stays selected once the dialog is gone.
    if (!page.wide()) selected = null;
    page.redraw();
    giveBack?.();
  });

  panel.addEventListener("keydown", (event) => {
    if (event.key === "Escape") giveBack?.();
  });

  return {
    selected: () => selected,

    open(id: string) {
      giveBack = page.returnTo(id);
      selected = id;
      page.redraw();
      if (page.docked()) {
        panel.querySelector("h2")?.focus();
      } else {
        drawDialog();
        dialog.showModal();
        dialog.scrollTop = 0;
        body.querySelector("h2")?.focus();
      }
    },

    /** Closes the dialog, leaving focus to whoever is changing the screen. */
    dismiss() {
      if (!dialog.open) return;
      giveBack = null;
      dialog.close();
    },

    /** Redraws an open dialog, so it never shows what is no longer true. */
    refreshDialog() {
      if (dialog.open) drawDialog();
    },

    /** The panel on a computer, showing `project`. */
    drawPanel(project: Project | null) {
      panel.hidden = !project;
      if (!project) return panel.replaceChildren();
      fill(panel, project, {
        label: "Back to the list",
        run: () => {
          giveBack = page.returnTo(project.id);
          giveBack();
        },
      });
    },
  };
}
