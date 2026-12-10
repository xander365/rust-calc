import "./style.css";
import { calculate } from "./api";

const form = document.querySelector<HTMLFormElement>("#calc-form")!;
const input = document.querySelector<HTMLInputElement>("#expression")!;
const output = document.querySelector<HTMLOutputElement>("#result")!;
const history = document.querySelector<HTMLOListElement>("#history")!;

function show(text: string, isError: boolean): void {
  output.textContent = text;
  output.classList.toggle("error", isError);
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  const expression = input.value.trim();
  if (!expression) return;

  try {
    const response = await calculate(expression);
    if ("error" in response) {
      show(`Error: ${response.error}`, true);
      return;
    }
    show(String(response.result), false);
    const item = document.createElement("li");
    item.textContent = `${expression} = ${response.result}`;
    item.addEventListener("click", () => {
      input.value = String(response.result);
      input.focus();
    });
    history.prepend(item);
    input.select();
  } catch {
    show("Error: could not reach the server", true);
  }
});
