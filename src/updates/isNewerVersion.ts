function parseVersion(version: string) {
  return version.replace(/^v/, "").split(".").map(Number);
}

/** Compares versions such as "v0.3.0" and "0.2.1". */
export function isNewerVersion(candidate: string, current: string) {
  const currentParts = parseVersion(current);
  for (const [index, candidatePart] of parseVersion(candidate).entries()) {
    const currentPart = currentParts[index] ?? 0;
    if (candidatePart !== currentPart) {
      return candidatePart > currentPart;
    }
  }
  return false;
}
