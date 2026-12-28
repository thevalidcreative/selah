import { describe, expect, it } from "vitest";

import { actionForKey, moveItem, toggledMode } from "./live";

function press(key: string, extra: object = {}) {
  return {
    key,
    repeat: false,
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    target: null,
    ...extra,
  };
}

/** Something on the page that answers `closest` for the given tag. */
function on(tag: string) {
  return {
    target: {
      closest: (selector: string) =>
        selector.split(", ").includes(tag) ? {} : null,
    } as unknown as EventTarget,
  };
}

describe("keys during a service", () => {
  it("moves with the arrows and with a clicker", () => {
    expect(actionForKey(press("ArrowRight"))).toBe("next");
    expect(actionForKey(press("PageDown"))).toBe("next");
    expect(actionForKey(press(" "))).toBe("next");
    expect(actionForKey(press("PageUp"))).toBe("previous");
  });

  it("hides the screen, with caps lock on or off", () => {
    expect(actionForKey(press("b"))).toBe("black");
    expect(actionForKey(press("B"))).toBe("black");
    expect(actionForKey(press("."))).toBe("black");
    expect(actionForKey(press("l"))).toBe("logo");
    expect(actionForKey(press("c"))).toBe("clear");
  });

  it("does nothing while someone is typing", () => {
    expect(actionForKey(press("b", on("input")))).toBeNull();
    expect(actionForKey(press(" ", on("textarea")))).toBeNull();
    expect(actionForKey(press("ArrowRight", on("[role='dialog']")))).toBeNull();
  });

  it("leaves shortcuts such as copy alone", () => {
    expect(actionForKey(press("c", { ctrlKey: true }))).toBeNull();
    expect(actionForKey(press("c", { metaKey: true }))).toBeNull();
  });

  it("does not run through the service when a key is held", () => {
    expect(actionForKey(press("ArrowRight", { repeat: true }))).toBeNull();
  });

  it("lets space press a focused button, while arrows still move", () => {
    expect(actionForKey(press(" ", on("button")))).toBeNull();
    expect(actionForKey(press("ArrowRight", on("button")))).toBe("next");
  });
});

describe("hiding the screen", () => {
  it("brings the slide back when pressed twice", () => {
    expect(toggledMode("normal", "black")).toBe("black");
    expect(toggledMode("black", "black")).toBe("normal");
    expect(toggledMode("black", "logo")).toBe("logo");
  });
});

describe("moving a plan item", () => {
  it("moves down and up", () => {
    expect(moveItem(["a", "b", "c"], 0, 2)).toEqual(["b", "c", "a"]);
    expect(moveItem(["a", "b", "c"], 2, 0)).toEqual(["c", "a", "b"]);
  });
});
