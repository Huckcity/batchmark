/*
 * The Pro licence key: checked by the same code as the command line, remembered in this browser.
 */

import { licence_check } from "./pkg/batchmark_designer_wasm.js";

const STORE = "batchmark.licence";

/** Storage that keeps working, for this visit only, when the browser blocks it. */
export const memory = {
  fallback: new Map(),
  get(name) {
    try {
      return localStorage.getItem(name);
    } catch {
      return this.fallback.get(name) ?? null;
    }
  },
  set(name, value) {
    try {
      localStorage.setItem(name, value);
    } catch {
      this.fallback.set(name, value);
    }
  },
  remove(name) {
    this.fallback.delete(name);
    try {
      localStorage.removeItem(name);
    } catch {
      // Nothing was stored.
    }
  },
};

export const licence = {
  key: "",
  /** `{ ok, email, expires }` or `{ ok: false, message }` for the key in use. */
  claims: { ok: false },

  get pro() {
    return this.claims.ok;
  },

  /** Take up the remembered key. A key that has stopped working is kept so the page can say why. */
  load() {
    const key = memory.get(STORE);
    if (key) this.accept(key);
    return this.claims;
  },

  accept(key) {
    const claims = JSON.parse(licence_check(key));
    this.key = claims.ok ? key.trim() : "";
    this.claims = claims;
    if (claims.ok) memory.set(STORE, this.key);
    return claims;
  },

  remove() {
    memory.remove(STORE);
    this.key = "";
    this.claims = { ok: false };
  },
};
