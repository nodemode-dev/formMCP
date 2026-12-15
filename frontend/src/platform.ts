export type Os = "macos" | "windows" | "linux" | "android" | "web";
export type Form = "desktop" | "tablet" | "phone";
export type Invoke = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;

type Chrome = { os?: string; own?: boolean };
type Android = { os?: string; form?: string };

const chrome = (window as unknown as { __FORMMCP_CHROME__?: Chrome }).__FORMMCP_CHROME__;
const android = (window as unknown as { __FORM_PLATFORM__?: Android }).__FORM_PLATFORM__;

export const OS: Os = android?.os === "android" ? "android" : chrome?.os === "macos" || chrome?.os === "windows" || chrome?.os === "linux" ? chrome.os : "web";
export const FORM: Form = android?.form === "tablet" || android?.form === "phone" ? android.form : "desktop";
export const OWN_TITLEBAR = OS === "windows" || (OS === "linux" && chrome?.own === true);
export const MAC = OS === "macos" || (OS === "web" && /Mac/.test(navigator.platform));

export function engineCall(invoke: Invoke | undefined, cmd: string, args: Record<string, unknown> = {}): Promise<unknown> {
  if (!invoke) return Promise.reject(new Error("open the FormMCP app for this"));
  return invoke("engine", { cmd, args });
}
