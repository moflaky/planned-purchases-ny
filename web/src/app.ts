// Holds the page's state and redraws from it. Events change `state` or the
// saved leads and then call `render`; nothing else writes to the screen.

import type { Project, ProjectsFile } from "./contract";
import { createLeadStore } from "./data/lead-store";
import { type LoadFailure, loadProjects } from "./data/load-projects";
import { areaFinder, areaName } from "./logic/areas";
import {
  countByArea,
  type FilterName,
  type Filters,
  filterProjects,
  filtersToClear,
  NO_FILTERS,
  type SortOrder,
  sortProjects,
} from "./logic/filters";
import { countText, formatDate } from "./logic/format";
import {
  addLead,
  listingOf,
  refreshDetails,
  removeLead,
  setStatus,
  STATUS_LABELS,
} from "./logic/leads";
import { COUNTIES } from "./map/ny-counties";
import { createCountyMap } from "./ui/county-map";
import { detailView } from "./ui/detail-view";
import { button, byId, el, setText } from "./ui/dom";
import { stageChoiceLabel, stageFilters, type Toggle, typeFilters } from "./ui/filter-bar";
import { createLeadsScreen } from "./ui/leads-screen";
import { createProjectList } from "./ui/project-list";

/** Where the map and detail move beside the list. Matches styles/wide.css. */
const WIDE = "(min-width: 1000px)";

const LOAD_MESSAGES: Record<LoadFailure, string> = {
  network: "Could not load the projects. Check your connection and try again.",
  invalid: "Could not read the project data: the file is damaged. Try again later.",
  version: "The project data is newer than this page. Try again to get the new page.",
};

export function startApp() {
  const state = {
    data: null as ProjectsFile | null,
    failure: null as LoadFailure | null,
    filters: { ...NO_FILTERS } as Filters,
    order: "newest" as SortOrder,
    /** The project being read, if the visitor chose one. */
    selectedId: null as string | null,
    mapOpen: false,
  };

  const areaOf = areaFinder(COUNTIES.map((c) => c.name));
  const store = createLeadStore(() => window.localStorage);
  const wide = window.matchMedia(WIDE);
  const dialog = byId<HTMLDialogElement>("detail-dialog");
  const panel = byId("detail-panel");
  let types: Toggle<string | null> | null = null;

  const stages = stageFilters(byId("stage-filters"), (stage) =>
    setFilters({ stage: state.filters.stage === stage ? null : stage }),
  );
  const list = createProjectList(byId("project-list"), {
    onOpen: openDetail,
    onToggleSave: toggleSave,
  });
  const map = createCountyMap(byId("map"), areaOf, (area) =>
    setFilters({ area: state.filters.area === area ? null : area }),
  );
  const leadsScreen = createLeadsScreen({
    onStatus(id, status) {
      store.change((leads) => setStatus(leads, id, status));
      announce(`Status set to ${STATUS_LABELS[status]}.`);
      render();
    },
    onRemove(id) {
      store.change((leads) => removeLead(leads, id));
      announce("Removed from My leads.");
      render();
      byId("leads-title").focus();
    },
    onOpen: openDetail,
  });

  const onLeads = () => location.hash === "#leads";
  const projectById = (id: string | null) =>
    state.data?.projects.find((p) => p.id === id) ?? null;

  function visibleProjects(data: ProjectsFile): Project[] {
    return sortProjects(filterProjects(data.projects, state.filters, areaOf), state.order);
  }

  function announce(text: string) {
    setText(byId("announce"), text);
  }

  /** "MRI, Under construction, in Erie County", or "" with no filters. */
  function filterWords(): string {
    const { type, stage, area } = state.filters;
    const words = [
      type && state.data?.equipment_types.find((t) => t.id === type)?.label,
      stage && stageChoiceLabel(stage),
      area && `in ${areaName(area)}`,
    ];
    return words.filter(Boolean).join(", ");
  }

  function announceResults() {
    if (!state.data) return;
    const shown = countText(visibleProjects(state.data).length);
    const order = state.order === "cost" ? "largest first" : "newest first";
    announce(`${shown}, ${order}${filterWords() ? `: ${filterWords()}` : ""}.`);
  }

  function setFilters(change: Partial<Filters>) {
    state.filters = { ...state.filters, ...change };
    render();
    announceResults();
  }

  function toggleSave(id: string) {
    const project = projectById(id);
    if (!project) return;
    const saved = store.read().some((lead) => lead.id === id);
    store.change((leads) => (saved ? removeLead(leads, id) : addLead(leads, project)));
    announce(saved ? "Removed from My leads." : "Saved to My leads.");
    render();
  }

  // ---- Detail -------------------------------------------------------------

  /** Where focus was asked from, to give it back on close. */
  let openedFrom: string | null = null;

  function openDetail(id: string) {
    openedFrom = id;
    state.selectedId = id;
    render();
    if (wide.matches && !onLeads()) {
      panel.querySelector("h2")?.focus();
    } else {
      renderDialog();
      dialog.showModal();
      dialog.scrollTop = 0;
      dialog.querySelector("h2")?.focus();
    }
  }

  function returnFocus() {
    if (!openedFrom) return;
    const target = onLeads()
      ? leadsScreen.detailsButton(openedFrom)
      : list.openButton(openedFrom);
    target?.focus();
  }

  function detailFor(project: Project, close: { label: string; run(): void }) {
    return detailView(project, {
      types: state.data!.equipment_types,
      saved: store.read().some((lead) => lead.id === project.id),
      onToggleSave: () => {
        const host = dialog.open ? dialog : panel;
        toggleSave(project.id);
        // The panel is redrawn by `render`; the dialog is not.
        if (dialog.open) renderDialog();
        host.querySelector<HTMLElement>(".save")?.focus();
      },
      close,
    });
  }

  function renderDialog() {
    const project = projectById(state.selectedId);
    if (project) {
      dialog.replaceChildren(...detailFor(project, { label: "Close", run: () => dialog.close() }));
    }
  }

  dialog.addEventListener("close", () => {
    // On a phone nothing stays selected once the dialog is gone.
    if (!wide.matches) state.selectedId = null;
    render();
    returnFocus();
  });

  panel.addEventListener("keydown", (event) => {
    if (event.key === "Escape") returnFocus();
  });

  // ---- Drawing ------------------------------------------------------------

  function renderEmpty(data: ProjectsFile, count: number) {
    const empty = byId("empty");
    empty.hidden = count > 0;
    if (count > 0) return empty.replaceChildren();
    if (!filterWords()) {
      return empty.replaceChildren(el("p", {}, "The data has no open projects right now."));
    }
    const names: Record<FilterName, string> = { type: "equipment", stage: "stage", area: "county" };
    const clearAll = button("Clear all filters", () => {
      setFilters(NO_FILTERS);
      byId("results").focus();
    }, { class: "secondary" });
    const choices = filtersToClear(data.projects, state.filters, areaOf).map((choice) =>
      button(
        `Clear the ${names[choice.filter]} filter to see ${countText(choice.count)}`,
        () => {
          setFilters({ [choice.filter]: null });
          byId("results").focus();
        },
        { class: "secondary" },
      ),
    );
    empty.replaceChildren(
      el("p", {}, `No projects match ${filterWords()}.`),
      ...(choices.length ? choices : [el("p", {}, "No single filter is the cause."), clearAll]),
    );
  }

  function renderProjects(data: ProjectsFile, savedIds: Set<string>) {
    const projects = visibleProjects(data);
    const counts = countByArea(data.projects, state.filters, areaOf);
    const { type, stage, area } = state.filters;
    const order = state.order === "cost" ? "largest first" : "newest first";

    types?.show(type);
    stages.show(stage);
    setText(byId("count"), `${countText(projects.length)}${area ? ` in ${areaName(area)}` : ""}`);
    setText(
      byId("subtitle"),
      `${countText(projects.length)} in ${area ? areaName(area) : "New York"}, ${order}`,
    );
    setText(byId("sort"), state.order === "newest" ? "Show largest first" : "Show newest first");

    const clearArea = byId("clear-area");
    clearArea.hidden = !area;
    if (area) {
      setText(clearArea, `${areaName(area)} ✕`);
      clearArea.setAttribute("aria-label", `${areaName(area)} ✕, clear the county filter`);
    }
    byId("clear-all").hidden = !(type || stage || area);

    const unmapped = byId("unmapped");
    unmapped.hidden = counts.unplaced === 0;
    setText(
      unmapped,
      `${countText(counts.unplaced)} ${counts.unplaced === 1 ? "is" : "are"} in the list but not on the map: ` +
        "county missing or unknown.",
    );

    // On a computer the panel shows the chosen project, or else the first.
    const reading = wide.matches
      ? (projects.find((p) => p.id === state.selectedId) ?? projects[0] ?? null)
      : null;

    list.render(projects, { savedIds, selectedId: reading?.id ?? null });
    renderEmpty(data, projects.length);
    map.render({
      byArea: counts.byArea,
      chosen: area,
      highlighted: reading ? areaOf(reading.county) : null,
    });

    if (reading) {
      panel.replaceChildren(
        ...detailFor(reading, { label: "Back to the list", run: () => {
          openedFrom = reading.id;
          returnFocus();
        } }),
      );
    } else {
      panel.replaceChildren();
    }
    panel.hidden = !reading;
  }

  function renderLoadState() {
    byId("load-state").hidden = state.data !== null;
    byId("content").hidden = state.data === null;
    byId("retry").hidden = !state.failure;
    const message = byId("load-message");
    message.setAttribute("role", state.failure ? "alert" : "status");
    setText(message, state.failure ? LOAD_MESSAGES[state.failure] : "Loading projects…");
  }

  function render() {
    const leads = store.read();
    const data = state.data;
    renderLoadState();

    let refreshed = "";
    if (data) {
      const built = formatDate(data.generated_at);
      // The state's own date matters only when it is older than the refresh.
      const source = formatDate(data.source_updated_at);
      refreshed = `Last refreshed ${built}${source === built ? "" : `, with state data from ${source}`}.`;
    }
    setText(byId("refreshed"), refreshed);
    setText(byId("leads-refreshed"), refreshed);
    const saved = leads.length ? ` (${leads.length})` : "";
    setText(byId("leads-link-bottom"), `Open my leads${saved}`);
    setText(byId("leads-link-top"), `My leads${saved}`);

    let listing = null;
    if (data) {
      const open = new Set(data.projects.map((p) => p.id));
      const closed = new Set(data.closed_ids);
      listing = (id: string) => listingOf(id, open, closed);
    }
    leadsScreen.render({ leads, listingOf: listing, problem: store.problem() });
    if (data) renderProjects(data, new Set(leads.map((lead) => lead.id)));
  }

  // ---- Screens, layout and loading ----------------------------------------

  function placeMap() {
    const panelNode = byId("map-panel");
    byId(wide.matches ? "map-slot-wide" : "map-slot-narrow").append(panelNode);
    panelNode.hidden = !wide.matches && !state.mapOpen;
  }

  function showScreen(moveFocus: boolean) {
    const leads = onLeads();
    if (dialog.open) dialog.close();
    byId("leads-screen").hidden = !leads;
    byId("projects-screen").hidden = leads;
    document.title = leads ? "My leads, Planned Purchases NY" : "Planned Purchases NY";
    render();
    if (!moveFocus) return;
    window.scrollTo(0, 0);
    if (leads) byId("leads-title").focus();
    else byId(wide.matches ? "leads-link-top" : "leads-link-bottom").focus();
  }

  async function load() {
    state.failure = null;
    renderLoadState();
    const result = await loadProjects();
    if (result.ok) {
      state.data = result.data;
      types = typeFilters(byId("type-filters"), result.data.equipment_types, (type) =>
        setFilters({ type }),
      );
      list.reset();
      const stored = store.read();
      const fresh = refreshDetails(stored, result.data.projects);
      if (JSON.stringify(fresh) !== JSON.stringify(stored)) {
        store.change((leads) => refreshDetails(leads, result.data.projects));
      }
    } else {
      state.failure = result.reason;
    }
    render();
  }

  byId("retry").addEventListener("click", async () => {
    // A newer data format needs a newer page, not just newer data.
    if (state.failure === "version") return location.reload();
    await load();
    if (state.data) byId("projects-title").focus();
    else byId("retry").focus();
  });
  byId("sort").addEventListener("click", () => {
    state.order = state.order === "newest" ? "cost" : "newest";
    render();
    announceResults();
  });
  byId("clear-area").addEventListener("click", () => {
    setFilters({ area: null });
    byId("sort").focus();
  });
  byId("clear-all").addEventListener("click", () => {
    setFilters(NO_FILTERS);
    byId("sort").focus();
  });
  byId("map-toggle").addEventListener("click", () => {
    state.mapOpen = !state.mapOpen;
    byId("map-toggle").setAttribute("aria-expanded", String(state.mapOpen));
    setText(byId("map-toggle"), state.mapOpen ? "Hide county map" : "Show county map");
    placeMap();
  });
  // The skip link must not count as a screen change.
  document.querySelector(".skip-link")!.addEventListener("click", (event) => {
    event.preventDefault();
    byId("results").focus();
  });

  wide.addEventListener("change", () => {
    if (dialog.open) dialog.close();
    placeMap();
    render();
  });
  window.addEventListener("hashchange", () => showScreen(true));
  // Another tab changed the saved leads.
  window.addEventListener("storage", () => render());

  placeMap();
  showScreen(false);
  void load();
}
