export type CalculateResponse = { result: number } | { error: string };

export async function calculate(expression: string): Promise<CalculateResponse> {
  const response = await fetch("/api/calculate", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ expression }),
  });
  try {
    return (await response.json()) as CalculateResponse;
  } catch {
    return { error: `server returned ${response.status} ${response.statusText}` };
  }
}
