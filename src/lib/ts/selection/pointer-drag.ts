import { edgeScrollSpeed, movedFarEnough, type Point } from "./selection-box";

const START_DISTANCE = 5;
const SCROLL_EDGE = 48;
const MAX_SCROLL_SPEED = 18;

export interface DragPosition {
  container: HTMLElement;
  start: Point;
  pointer: Point;
}

export interface DragSteps {
  begin: (position: DragPosition) => void;
  update: (position: DragPosition) => void;
  drop: () => void;
  cancel: () => void;
  end: () => void;
}

export function contentPoint(container: HTMLElement, pointer: Point): Point {
  const bounds = container.getBoundingClientRect();
  const x = Math.min(Math.max(pointer.x - bounds.left, 0), container.clientWidth);
  const y = Math.min(Math.max(pointer.y - bounds.top, 0), container.clientHeight);
  return { x: x + container.scrollLeft, y: y + container.scrollTop };
}

function ignoreNextClick() {
  const ignore = (event: MouseEvent) => {
    event.preventDefault();
    event.stopPropagation();
  };
  window.addEventListener("click", ignore, { capture: true, once: true });
  setTimeout(() => window.removeEventListener("click", ignore, true));
}

export class PointerDrag {
  private position: DragPosition | null = null;
  private moving = false;
  private frame = 0;
  private steps: DragSteps;

  constructor(steps: DragSteps) {
    this.steps = steps;
  }

  press(event: PointerEvent, container: HTMLElement) {
    if (this.position) return;
    const pointer = { x: event.clientX, y: event.clientY };
    this.position = { container, start: contentPoint(container, pointer), pointer };
    window.addEventListener("pointermove", this.move);
    window.addEventListener("pointerup", this.release);
    window.addEventListener("pointercancel", this.stop);
    window.addEventListener("blur", this.stop);
    window.addEventListener("keydown", this.cancelOnEscape, true);
  }

  stop = () => {
    if (!this.position) return;
    const wasMoving = this.moving;
    cancelAnimationFrame(this.frame);
    this.position = null;
    this.moving = false;
    window.removeEventListener("pointermove", this.move);
    window.removeEventListener("pointerup", this.release);
    window.removeEventListener("pointercancel", this.stop);
    window.removeEventListener("blur", this.stop);
    window.removeEventListener("keydown", this.cancelOnEscape, true);
    if (wasMoving) this.steps.end();
  };

  private move = (event: PointerEvent) => {
    const position = this.position;
    if (!position) return;
    if (event.buttons === 0) {
      this.stop();
      return;
    }
    position.pointer = { x: event.clientX, y: event.clientY };
    if (this.moving) return;
    if (!movedFarEnough(position.start, contentPoint(position.container, position.pointer), START_DISTANCE)) return;
    window.getSelection()?.removeAllRanges();
    this.moving = true;
    this.steps.begin(position);
    this.update();
  };

  private release = (event: PointerEvent) => {
    if (this.position && this.moving) {
      this.position.pointer = { x: event.clientX, y: event.clientY };
      ignoreNextClick();
      this.steps.update(this.position);
      this.steps.drop();
    }
    this.stop();
  };

  private cancelOnEscape = (event: KeyboardEvent) => {
    if (event.key !== "Escape" || !this.moving) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    this.steps.cancel();
    window.addEventListener("pointerup", ignoreNextClick, { once: true });
    this.stop();
  };

  private update = () => {
    if (!this.position) return;
    this.scrollNearEdges(this.position);
    this.steps.update(this.position);
    this.frame = requestAnimationFrame(this.update);
  };

  private scrollNearEdges({ container, pointer }: DragPosition) {
    const bounds = container.getBoundingClientRect();
    const speed = edgeScrollSpeed(pointer.y, bounds.top, bounds.bottom, SCROLL_EDGE, MAX_SCROLL_SPEED);
    if (speed !== 0) container.scrollTop += speed;
  }
}
