const SPECIAL_IN_PATH = /[\s%?#<>\\]/g;

function linkPath(path: string) {
  return path.replace(SPECIAL_IN_PATH, encodeURIComponent).replace(/\(/g, "%28").replace(/\)/g, "%29");
}

function nameWithoutEnding(path: string) {
  return (path.split("/").pop() ?? path).replace(/\.[^.]+$/, "");
}

export function markdownImage(path: string, description = nameWithoutEnding(path)) {
  return `![${description.replace(/[[\]\\]/g, "\\$&")}](${linkPath(path)})`;
}
