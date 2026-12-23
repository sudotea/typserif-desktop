export function refreshWhileVisible(refresh: () => unknown, intervalMs: number): () => void {
  const refreshIfVisible = () => {
    if (document.visibilityState === "visible") refresh();
  };

  refresh();
  const timer = setInterval(refreshIfVisible, intervalMs);
  document.addEventListener("visibilitychange", refreshIfVisible);

  return () => {
    clearInterval(timer);
    document.removeEventListener("visibilitychange", refreshIfVisible);
  };
}
