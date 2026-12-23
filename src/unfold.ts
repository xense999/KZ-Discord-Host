import { LogicalSize, PhysicalPosition, currentMonitor, getCurrentWindow } from "@tauri-apps/api/window";

/** The main window's two sizes; tauri.conf.json starts it at the narrow one. */
const NARROW = 420;
const WIDE = 960;
const HEIGHT = 640;
/** How long the frame slides. */
export const SLIDE_MS = 240;

const win = getCurrentWindow();
let grown = false;
/** Where the window was, and where it had to go to fit on the screen. */
let moved: { from: PhysicalPosition; to: PhysicalPosition } | null = null;

/** Grows to the right. Only a window too close to the screen's right edge moves left first. */
export async function growWindow() {
  if (grown) return;
  grown = true;
  const [from, screen] = await Promise.all([win.outerPosition(), currentMonitor()]);
  if (screen) {
    const over = from.x + WIDE * screen.scaleFactor - (screen.position.x + screen.size.width);
    if (over > 0) {
      const to = new PhysicalPosition(Math.max(screen.position.x, Math.round(from.x - over)), from.y);
      moved = { from, to };
      await win.setPosition(to);
    }
  }
  await win.setSize(new LogicalSize(WIDE, HEIGHT));
}

/** Goes back to where it was, unless the user has dragged it since. */
export async function shrinkWindow() {
  grown = false;
  await win.setSize(new LogicalSize(NARROW, HEIGHT));
  if (!moved) return;
  const { from, to } = moved;
  moved = null;
  const at = await win.outerPosition();
  if (at.x === to.x && at.y === to.y) await win.setPosition(from);
}
