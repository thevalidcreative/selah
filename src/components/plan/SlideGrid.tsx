import SlidePreview from "@/components/plan/SlidePreview";
import type { SlideLook } from "@/hooks/useSlideLook";
import { cn } from "@/lib/utils";
import type { Plan } from "@/types";

/** Keeps the keyboard on the page, so a clicker still moves the slides. */
const keepFocus = (event: React.MouseEvent) => event.preventDefault();

/** Every slide of a service, ready to be pressed. */
export default function SlideGrid({
  plan,
  currentId,
  look,
  onShow,
}: {
  plan: Plan;
  currentId?: string;
  look: SlideLook;
  onShow: (slideId: string) => void;
}) {
  return plan.entries
    .filter((entry) => entry.slides.length > 0 && !entry.problem)
    .map((entry) => (
      <section
        key={entry.itemId}
        id={`entry-${entry.itemId}`}
        className="scroll-mt-3"
      >
        <h2 className="mb-1.5 text-sm font-semibold">{entry.title}</h2>
        <div className="grid grid-cols-[repeat(auto-fill,minmax(10rem,1fr))] gap-2.5">
          {entry.slides.map((slide, index) => (
            <button
              key={slide.id}
              type="button"
              aria-current={slide.id === currentId}
              aria-label={`Show ${entry.title}, slide ${index + 1}`}
              onMouseDown={keepFocus}
              onClick={() => onShow(slide.id)}
              className={cn(
                "overflow-hidden rounded-lg border-2 border-border outline-none hover:border-muted-foreground/60 focus-visible:ring-2 focus-visible:ring-ring",
                slide.id === currentId &&
                  "border-success hover:border-success",
              )}
            >
              <SlidePreview item={slide} look={look} />
            </button>
          ))}
        </div>
      </section>
    ));
}
