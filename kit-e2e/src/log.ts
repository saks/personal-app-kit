/** One `e2e: …` line on stderr, so harness output stands apart from the spec reporter. */
export function e2eLog(message: string): void {
  process.stderr.write(`e2e: ${message}\n`);
}
