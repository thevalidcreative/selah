import { useLayoutEffect, type DependencyList, type RefObject } from "react";

/**
 * Draws words smaller until they fit, by setting `--pres-fit` on the element.
 *
 * `deps` is everything that changes how much room the words need.
 */
export function useFit(
  ref: RefObject<HTMLElement | null>,
  deps: DependencyList,
): void {
  useLayoutEffect(() => {
    const element = ref.current;
    if (!element) {
      return undefined;
    }
    const fit = () => {
      for (let scale = 1; scale >= 0.35; scale -= 0.05) {
        element.style.setProperty("--pres-fit", scale.toFixed(2));
        if (element.scrollHeight <= element.clientHeight + 1) {
          break;
        }
      }
    };
    fit();
    void document.fonts.ready.then(fit);
    // The room can change as well: another screen, or a message above.
    const room = new ResizeObserver(fit);
    room.observe(element);
    return () => room.disconnect();
    // The caller names what matters; the ref itself never changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);
}
