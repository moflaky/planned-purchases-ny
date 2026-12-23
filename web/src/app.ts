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
import { countText, formatDayInNewYork, staleWarning } from "./logic/format";
import { listingOf } from "./logic/leads";
import { COUNTIES } from "./map/ny-counties";
import { createCountyMap } from "./ui/county-map";
import { createAnnouncer } from "./ui/announce";
import { button, byId, el, setText } from "./ui/dom";
import { stageChoiceLabel, stageFilters, type Toggle, typeFilters } from "./ui/filter-bar";
import { createLeadsScreen } from "./ui/leads-screen";
import { createProjectList } from "./ui/project-list";
import { keepingFocus } from "./ui/focus";
import { showWarning, storageWarning } from "./ui/storage-warning";
import { createDetail } from "./detail";
import { createSavedLeads } from "./saved-leads";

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
    mapOpen: false,
  };

  const areaOf = areaFinder(COUNTIES.map((c) => c.name));
  const wide = window.matchMedia(WIDE);
  const dialog = byId<HTMLDialogElement>("detail-dialog");
  let types: Toggle<string | null> | null = null;

  const announce = createAnnouncer(() => byId(dialog.open ? "announce-dialog" : "announce"));
  const saved = createSavedLeads(
    createLeadStore(() => window.localStorage),
    announce,
    () => render(),
  );

  const stages = stageFilters(byId("stage-filters"), (stage) =>
    setFilters({ stage: state.filters.stage === stage ? null : stage }),
  );
  const list = createProjectList(byId("project-list"), {
    onOpen: (id) => detail.open(id),
    onToggleSave: toggleSave,
  });
  const map = createCountyMap(byId("map"), areaOf, (area) =>
    setFilters({ area: state.filters.area === area ? null : area }),
  );
  const leadsScreen = createLeadsScreen({
    onStatus: (id, status) => saved.setStatus(id, status),
    onRemove(id) {
      saved.remove(id);
      byId("leads-title").focus();
    },
    onOpen: (id) => detail.open(id),
  });

  const onLeads = () => location.hash === "#leads";
  const projectById = (id: string | null) =>
    state.data?.projects.find((p) => p.id === id) ?? null;

  function visibleProjects(data: ProjectsFile): Project[] {
    return sortProjects(filterProjects(data.projects, state.filters, areaOf), state.order);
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
    if (project) saved.toggle(project);
  }

  // ---- Detail -------------------------------------------------------------

  const detail = createDetail({
    project: projectById,
    view: (project) => ({
      types: state.data!.equipment_types,
      saved: saved.has(project.id),
      warning: storageWarning(saved.problem()),
      onToggleSave: () => saved.toggle(project),
    }),
    docked: () => wide.matches && !onLeads(),
    wide: () => wide.matches,
    redraw: () => render(),
    returnTo(id) {
      if (!onLeads()) return () => list.openButton(id)?.focus();
      const index = leadsScreen.position(id);
      return () => leadsScreen.focusLead(id, index, "details");
    },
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
    }, { class: "secondary", "data-key": "all" });
    const choices = filtersToClear(data.projects, state.filters, areaOf).map((choice) =>
      button(
        `Clear the ${names[choice.filter]} filter to see ${countText(choice.count)}`,
        () => {
          setFilters({ [choice.filter]: null });
          byId("results").focus();
        },
        { class: "secondary", "data-key": choice.filter },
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
      ? (projects.find((p) => p.id === detail.selected()) ?? projects[0] ?? null)
      : null;

    list.render(projects, { savedIds, selectedId: reading?.id ?? null });
    keepingFocus(byId("empty"), () => renderEmpty(data, projects.length));
    map.render({
      byArea: counts.byArea,
      chosen: area,
      highlighted: reading ? areaOf(reading.county) : null,
    });

    detail.drawPanel(reading);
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
    const leads = saved.list();
    const data = state.data;
    renderLoadState();

    let refreshed = "";
    if (data) {
      const built = formatDayInNewYork(data.generated_at);
      // The state's own date matters only when it is older than the refresh.
      const source = formatDayInNewYork(data.source_updated_at);
      refreshed = `Last refreshed ${built}${source === built ? "" : `, with state data from ${source}`}.`;
    }
    setText(byId("refreshed"), refreshed);
    setText(byId("leads-refreshed"), refreshed);
    const stale = data ? staleWarning(data.generated_at, Date.now()) : "";
    for (const node of document.querySelectorAll<HTMLElement>(".stale-warning")) {
      setText(node, stale);
      node.hidden = !stale;
    }
    const count = leads.length ? ` (${leads.length})` : "";
    setText(byId("leads-link-bottom"), `Open my leads${count}`);
    setText(byId("leads-link-top"), `My leads${count}`);
    for (const node of document.querySelectorAll<HTMLElement>(".page-warning")) {
      showWarning(node, saved.problem());
    }

    let listing = null;
    if (data) {
      const open = new Set(data.projects.map((p) => p.id));
      const closed = new Set(data.closed_ids);
      listing = (id: string) => listingOf(id, open, closed);
    }
    leadsScreen.render({ leads, listingOf: listing });
    if (data) renderProjects(data, new Set(leads.map((lead) => lead.id)));
    detail.refreshDialog();
  }

  // ---- Screens, layout and loading ----------------------------------------

  function placeMap() {
    const panelNode = byId("map-panel");
    byId(wide.matches ? "map-slot-wide" : "map-slot-narrow").append(panelNode);
    panelNode.hidden = !wide.matches && !state.mapOpen;
  }

  function showScreen(moveFocus: boolean) {
    const leads = onLeads();
    detail.dismiss();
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
      saved.refresh(result.data.projects);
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
    // Draws the pins now rather than a frame after the map appears.
    render();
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
