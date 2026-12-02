/* tslint:disable */
/* eslint-disable */

/**
 * Emit the label as a ZPL II command stream at the document's DPI.
 */
export function emit_zpl(doc_json: string): string;

/**
 * Contract revision and package version, shown in the page footer.
 */
export function engine_version(): string;

/**
 * Parse, validate and canonicalise a GS1 element string. Always returns JSON:
 * `{ ok, canonical, elements, issues, digital_link, fnc1 }`.
 */
export function gs1_check(text: string): string;

/**
 * Laid-out items and diagnostics, for the designer's status strip. Coordinates are device
 * pixels at `dpi_value`.
 */
export function layout_json(doc_json: string, dpi_value: number): string;

/**
 * Render the first label page to a PNG (8-bit grayscale, monochrome source).
 */
export function render_png(doc_json: string, dpi_value: number): Uint8Array;

/**
 * Render the first label page to SVG.
 */
export function render_svg(doc_json: string, dpi_value: number): string;

/**
 * Encoded geometry for a payload, used by the designer to size a symbol to the stock.
 * `symbology` is a contract name: `code128`, `gs1-128`, `qr`, `data-matrix`.
 */
export function symbol_info(symbology_name: string, data: string, gs1: boolean): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly emit_zpl: (a: number, b: number) => [number, number, number, number];
    readonly engine_version: () => [number, number];
    readonly gs1_check: (a: number, b: number) => [number, number];
    readonly layout_json: (a: number, b: number, c: number) => [number, number, number, number];
    readonly render_png: (a: number, b: number, c: number) => [number, number, number, number];
    readonly render_svg: (a: number, b: number, c: number) => [number, number, number, number];
    readonly symbol_info: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
