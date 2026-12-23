// The equipment and stage buttons. They are built once per data file and then
// only updated, so the focused button stays focused.

import type { EquipmentType, Stage } from "../contract";
import { button } from "./dom";

export interface Toggle<T> {
  show(selected: T): void;
}

const STAGE_CHOICES: [Stage, string][] = [
  ["review", "Under state review"],
  ["approved", "Approved, not started"],
  ["construction", "Under construction"],
];

function toggles<T>(
  host: HTMLElement,
  choices: [T, string][],
  onPress: (value: T) => void,
): Toggle<T> {
  const buttons = choices.map(([value, label]) => {
    const node = button(label, () => onPress(value));
    return { value, node };
  });
  host.replaceChildren(...buttons.map((b) => b.node));
  return {
    show(selected) {
      for (const { value, node } of buttons) {
        node.setAttribute("aria-pressed", String(value === selected));
      }
    },
  };
}

/** One button per type in the file, after "All". */
export function typeFilters(
  host: HTMLElement,
  types: readonly EquipmentType[],
  onPick: (type: string | null) => void,
): Toggle<string | null> {
  return toggles<string | null>(
    host,
    [[null, "All"], ...types.map((t): [string, string] => [t.id, t.label])],
    onPick,
  );
}

export function stageFilters(
  host: HTMLElement,
  onPress: (stage: Stage) => void,
): Toggle<Stage | null> {
  return toggles<Stage | null>(host, STAGE_CHOICES, (stage) => onPress(stage!));
}

export function stageChoiceLabel(stage: Stage): string {
  return STAGE_CHOICES.find(([value]) => value === stage)![1];
}
