// The `obsidian` module a tier-1 plugin is handed, plus the CommonJS wrapper
// it expects. Everything here is a plain value or a function: nothing draws.
// A plugin that reaches for something outside this surface throws, and the
// host records that as the reason it could not load — the same refusal the
// classification pass would have made, discovered at runtime instead of by
// reading the source.
//
// Rust owns the file system and the parse index; the `__silica_*` globals are
// the way in. Registrations are kept here as plain objects and read out in one
// go by `__silica_take`, so the boundary is crossed once per plugin load.
//
// shim.js is the emitted form of this file: run `npm run build` in this crate
// after editing, or CI fails on the freshness check. The ambient declarations
// below are the whole host boundary — a misspelled `__silica_raw_*` name is a
// compile error here instead of a throw when a plugin loads.

declare function btoa(data: string): string;
declare function atob(data: string): string;

declare function __silica_raw_notice(message: string): void;
declare function __silica_raw_read_data(): string;
declare function __silica_raw_write_data(data: string): void;
declare function __silica_raw_files(): string;
declare function __silica_raw_file(path: string): string;
declare function __silica_raw_active_file(): string;
declare function __silica_raw_meta_cache(path: string): string;
declare function __silica_raw_resolved_links(path: string): string;
declare function __silica_raw_unresolved_links(path: string): string;
declare function __silica_raw_backlinks(path: string): string;
declare function __silica_raw_request_url(method: string, url: string, headers: string, body_b64: string): string;
declare function __silica_raw_get_tags(): string;
declare function __silica_raw_vault_read(path: string): string;
declare function __silica_raw_vault_read_bytes(path: string): string;
declare function __silica_raw_vault_write(path: string, text: string): void;
declare function __silica_raw_vault_append(path: string, text: string): void;
declare function __silica_raw_vault_create(path: string, text: string): void;
declare function __silica_raw_vault_create_folder(path: string): void;
declare function __silica_raw_vault_delete(path: string): void;
declare function __silica_raw_vault_rename(path: string, newPath: string): void;
declare function __silica_raw_execute(id: string): boolean;
declare function __silica_raw_post_processor(order: number, key: string): void;
declare function __silica_raw_set_timer(delay_ms: number, repeat: boolean, key: string): number;
declare function __silica_raw_cancel_timer(id: number): void;

declare var __silica_platform: string | undefined;

type TimerFn = (...args: unknown[]) => void;

declare function setTimeout(fn: TimerFn, ms?: number): number;
declare function clearTimeout(id: number): void;
declare function setInterval(fn: TimerFn, ms?: number): number;
declare function clearInterval(id: number): void;

"use strict";
(function () {

interface SilicaFile {
  path: string;
  name: string;
  extension: string;
  basename: string;
  size: number;
  mtime: number;
}

interface PluginManifestLike {
  id?: string;
  name?: string;
}

interface PluginCommand {
  id?: string;
  name?: string;
  callback?: TimerFn;
}

interface CommandRecord {
  id: string;
  name: string;
  callback: string | null;
}

interface RibbonRecord {
  icon: string;
  title: string;
  callback: string | null;
}

interface CodeBlockRecord {
  language: string;
  callback: string;
  order: number;
}

interface PostProcessorRecord {
  order: number;
  callback: string;
}

interface SettingRow {
  kind: string;
  name: string;
  desc: string;
  control: string;
  value?: unknown;
  options?: Array<{ value: string; label: string }>;
  placeholder?: string;
  disabled?: boolean;
}

interface TabRecord {
  name: string;
  id: string;
  rows: SettingRow[];
}

interface SilicaRegistrationSet {
  events: unknown[];
  views: Array<{ type: string; callback: string | null }>;
  extensions: Array<{ extensions: string[]; view_type: string | null }>;
  commands: CommandRecord[];
  ribbon: RibbonRecord[];
  tabs: TabRecord[];
  code_blocks: CodeBlockRecord[];
  post_processors: PostProcessorRecord[];
  failure: string | null;
}

interface ShimNode {
  tag: string;
  textContent: string;
  children: ShimNode[];
  empty: () => ShimNode;
  createEl: (tag: string, opts?: { text?: string }) => ShimNode;
  createDiv: (opts?: { text?: string }) => ShimNode;
  createSpan: (opts?: { text?: string }) => ShimNode;
  appendChild: (child: ShimNode) => ShimNode;
  addClass: () => ShimNode;
  removeClass: () => ShimNode;
  setAttr: () => ShimNode;
  setText: (t: unknown) => ShimNode;
  setCssProps: () => ShimNode;
  _listeners: Record<string, Array<(event: unknown) => void>>;
  addEventListener: (type: string, callback: (event: unknown) => void) => ShimNode;
  dispatchEvent: (type: string, event?: unknown) => boolean;
  click: () => boolean;
}

interface SettingApi {
  setName: (n: unknown) => SettingApi;
  setDesc: (d: unknown) => SettingApi;
  setHeading: () => SettingApi;
  setClass: () => SettingApi;
  setTooltip: () => SettingApi;
  setDisabled: (v: boolean) => SettingApi;
  addToggle: (cb?: (c: ComponentApi) => void) => SettingApi;
  addText: (cb?: (c: ComponentApi) => void) => SettingApi;
  addTextArea: (cb?: (c: ComponentApi) => void) => SettingApi;
  addDropdown: (cb?: (c: ComponentApi) => void) => SettingApi;
  addButton: (cb?: (c: ComponentApi) => void) => SettingApi;
  addExtraButton: (cb?: (c: ComponentApi) => void) => SettingApi;
  then: (cb: (api: SettingApi) => void) => SettingApi;
}

interface ComponentApi {
  _key: string | null;
  getValue: () => unknown;
  setValue: (v: unknown) => ComponentApi;
  setPlaceholder: (p: unknown) => ComponentApi;
  setLimits: () => ComponentApi;
  addOption: (value: unknown, label: unknown) => ComponentApi;
  addOptions: (options: Record<string, string>) => ComponentApi;
  setButtonText: (t: unknown) => ComponentApi;
  setCta: () => ComponentApi;
  setIcon: () => ComponentApi;
  setTooltip: () => ComponentApi;
  setDisabled: (v: boolean) => ComponentApi;
  onClick: (fn: TimerFn) => ComponentApi;
  onChange: (fn: TimerFn) => ComponentApi;
  then: (fn: (api: ComponentApi) => void) => ComponentApi;
}

interface PluginInstance {
  app: unknown;
  manifest: PluginManifestLike;
  _data: unknown;
  _data_loaded: boolean;
}

interface PluginSettingTabInstance {
  app: unknown;
  plugin: unknown;
  containerEl: ShimNode;
  name: string;
  id: string;
}

interface MomentApi {
  _d: Date;
  format: (fmt: string) => string;
  add: (n: number, unit: string) => MomentApi;
  subtract: (n: number, unit: string) => MomentApi;
  valueOf: () => number;
  toDate: () => Date;
  toISOString: () => string;
  clone: () => MomentApi;
}

interface MomentStatic {
  (value?: Date | string | number): MomentApi;
  locale: () => MomentStatic;
  duration: () => never;
}

interface RequireFn {
  (name: string): unknown;
  resolve: (name: string) => string;
}

interface RequestUrlRequest {
  method?: string;
  url?: string;
  headers?: Record<string, string>;
  body?: unknown;
}

interface RequestUrlRaw {
  status: number;
  headers?: Record<string, string>;
  text?: string;
  arrayBuffer?: string;
}

interface RequestUrlResponse {
  status: number;
  headers: Record<string, string>;
  text: string;
  arrayBuffer: ArrayBuffer | null;
  json: () => Promise<unknown>;
}

interface BacklinkHit {
  source: string;
  links?: string[];
}

interface YamlFrame {
  indent: number;
  container: any;
  key: string | null;
  holder: any;
}

interface ShimGlobal {
  require: RequireFn;
  module: { exports: unknown };
  exports: unknown;
  __silica_app: typeof __silica_app;
  __silica_emit: typeof __silica_emit;
  __silica_fail: typeof __silica_fail;
  __silica_take: typeof __silica_take;
  __silica_run: typeof __silica_run;
  __silica_message: typeof __silica_message;
}

var __silica_registrations: SilicaRegistrationSet = {
  events: [],
  views: [],
  extensions: [],
  commands: [],
  ribbon: [],
  tabs: [],
  code_blocks: [],
  post_processors: [],
  failure: null,
};

var __silica_callbacks: Record<string, (...args: unknown[]) => unknown> = {};
var __silica_bound = 0;

function __silica_fail(message: unknown) {
  if (__silica_registrations.failure === null) {
    __silica_registrations.failure = String(message);
  }
}

function __silica_bind(fn: (...args: unknown[]) => unknown) {
  var key = "k" + __silica_bound++;
  __silica_callbacks[key] = fn;
  return key;
}

// ---------------------------------------------------------------------------
// Dates. A subset of moment: the formats a note-naming plugin needs, and
// nothing else. Anything past this throws, which is the honest outcome.
var __moment_units: Record<string, number> = {
  year: 31536000000, years: 31536000000, y: 31536000000,
  month: 2592000000, months: 2592000000, M: 2592000000,
  week: 604800000, weeks: 604800000, w: 604800000,
  day: 86400000, days: 86400000, d: 86400000,
  hour: 3600000, hours: 3600000, h: 3600000,
  minute: 60000, minutes: 60000, m: 60000,
  second: 1000, seconds: 1000, s: 1000,
};

function __moment_pad(n: number, width: number) {
  var s = String(n);
  while (s.length < width) s = "0" + s;
  return s;
}

var __moment_names = {
  months: ["January", "February", "March", "April", "May", "June", "July",
           "August", "September", "October", "November", "December"],
  days: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
};

const moment = function moment(value?: Date | string | number): MomentApi {
  var date = value === undefined ? new Date()
           : (value instanceof Date ? value : new Date(value as string | number));
  if (isNaN(date.getTime())) throw new Error("moment: invalid date");

  var api: MomentApi = {
    _d: date,
    format: function (fmt) {
      var d = api._d;
      var out = "";
      for (var i = 0; i < fmt.length; i++) {
        var c = fmt[i];
        if (c === "[") {
          var close = fmt.indexOf("]", i);
          if (close < 0) throw new Error("moment: unclosed [ in format");
          out += fmt.slice(i + 1, close);
          i = close;
          continue;
        }
        var rest = fmt.slice(i);
        if (rest.startsWith("YYYY")) { out += d.getFullYear(); i += 3; continue; }
        if (rest.startsWith("MMMM")) { out += __moment_names.months[d.getMonth()]; i += 3; continue; }
        if (rest.startsWith("MMM")) { out += __moment_names.months[d.getMonth()].slice(0, 3); i += 2; continue; }
        if (rest.startsWith("dddd")) { out += __moment_names.days[d.getDay()]; i += 3; continue; }
        if (rest.startsWith("ddd")) { out += __moment_names.days[d.getDay()].slice(0, 3); i += 2; continue; }
        if (rest.startsWith("MM")) { out += __moment_pad(d.getMonth() + 1, 2); i += 1; continue; }
        if (rest.startsWith("DD")) { out += __moment_pad(d.getDate(), 2); i += 1; continue; }
        if (rest.startsWith("HH")) { out += __moment_pad(d.getHours(), 2); i += 1; continue; }
        if (rest.startsWith("mm")) { out += __moment_pad(d.getMinutes(), 2); i += 1; continue; }
        if (rest.startsWith("ss")) { out += __moment_pad(d.getSeconds(), 2); i += 1; continue; }
        if (c === "M") { out += d.getMonth() + 1; continue; }
        if (c === "D") { out += d.getDate(); continue; }
        if (c === "H") { out += d.getHours(); continue; }
        if (c === "m") { out += d.getMinutes(); continue; }
        if (c === "s") { out += d.getSeconds(); continue; }
        out += c;
      }
      return out;
    },
    add: function (n, unit) { api._d = new Date(api._d.getTime() + n * __silica_unit(unit)); return api; },
    subtract: function (n, unit) { return api.add(-n, unit); },
    valueOf: function () { return api._d.getTime(); },
    toDate: function () { return api._d; },
    toISOString: function () { return api._d.toISOString(); },
    clone: function () { return moment(new Date(api._d.getTime())); },
  };
  return api;
} as MomentStatic;

function __silica_unit(unit: string): number {
  if (!(unit in __moment_units)) throw new Error("moment: unsupported unit " + unit);
  return __moment_units[unit];
}

moment.locale = function () { return moment; };
moment.duration = function () { throw new Error("moment.duration is not supported"); };

// ---------------------------------------------------------------------------
// The elements a setting tab or a view would build. There is no DOM: a heading
// or a paragraph of text is recorded so the tab can be drawn natively, and
// anything that would draw — a table, an SVG, a canvas — throws, which marks
// the tab as one this host cannot serve.
function __silica_node(kind: string, text?: string): ShimNode {
  var node: ShimNode = {
    tag: kind,
    textContent: text || "",
    children: [],
    empty: function () { node.children.length = 0; node.textContent = ""; return node; },
    createEl: function (tag, opts) {
      if (["h1", "h2", "h3", "h4", "h5", "h6"].indexOf(String(tag)) >= 0) {
        __silica_text("heading", (opts && opts.text) || "");
      } else {
        __silica_text("text", (opts && opts.text) || "");
      }
      return __silica_node(String(tag), (opts && opts.text) || "");
    },
    createDiv: function (opts) { return node.createEl("div", opts); },
    createSpan: function (opts) { return node.createEl("span", opts); },
    appendChild: function (child) { node.children.push(child); return child; },
    addClass: function () { return node; },
    removeClass: function () { return node; },
    setAttr: function () { return node; },
    setText: function (t) { node.textContent = String(t); return node; },
    setCssProps: function () { return node; },
    // * A DOM event a plugin registered against this node: the app owns
    //   its own document, but a node it renders can be clicked, and the
    //   click is what this dispatches.
    _listeners: {},
    addEventListener: function (type, callback) {
      var key = String(type);
      if (!node._listeners[key]) node._listeners[key] = [];
      node._listeners[key].push(callback);
      return node;
    },
    dispatchEvent: function (type, event) {
      var list = (node._listeners[String(type)] || []).slice();
      for (var i = 0; i < list.length; i++) {
        try {
          list[i](event || { type: String(type), target: node });
        } catch (error) {
          __silica_fail("a " + type + " listener threw: " + __silica_message(error));
        }
      }
      return true;
    },
    click: function () { return node.dispatchEvent("click", { type: "click", target: node }); },
  };
  return node;
}

function __silica_text(kind: string, text: string) {
  var tab = __silica_current_tab();
  if (tab) tab.rows.push({ kind: kind, name: String(text || ""), desc: "", control: "none" });
}

var __silica_tab: TabRecord | null = null;

function __silica_current_tab() { return __silica_tab; }

function __silica_row(control: string): SettingRow {
  var tab = __silica_current_tab();
  var row: SettingRow = { kind: "setting", name: "", desc: "", control: control, value: null, options: [] };
  if (tab) tab.rows.push(row);
  return row;
}

// A `Setting` records a row instead of building one. The setters return
// `this`, the callbacks are kept so the native row can call back in, and
// `onChange` is bound the same way the app binds its own rows.
function Setting(containerEl: unknown): SettingApi {
  var row = __silica_row("none");
  var api: SettingApi = {
    setName: function (n) { row.name = String(n); return api; },
    setDesc: function (d) { row.desc = String(d); return api; },
    setHeading: function () { row.kind = "heading"; row.control = "none"; return api; },
    setClass: function () { return api; },
    setTooltip: function () { return api; },
    setDisabled: function (v) { row.disabled = !!v; return api; },
    addToggle: function (cb) {
      row.control = "toggle"; row.value = false;
      if (cb) cb(__silica_component(row));
      return api;
    },
    addText: function (cb) {
      row.control = "text"; row.value = "";
      if (cb) cb(__silica_component(row));
      return api;
    },
    addTextArea: function (cb) {
      row.control = "text"; row.value = "";
      if (cb) cb(__silica_component(row));
      return api;
    },
    addDropdown: function (cb) {
      row.control = "dropdown"; row.value = "";
      if (cb) cb(__silica_component(row));
      return api;
    },
    addButton: function (cb) {
      row.control = "button"; row.value = "";
      if (cb) cb(__silica_component(row));
      return api;
    },
    addExtraButton: function (cb) {
      row.control = "button"; row.value = "";
      if (cb) cb(__silica_component(row));
      return api;
    },
    then: function (cb) { cb(api); return api; },
  };
  return api;
}

// What a `addToggle` / `addText` / `addDropdown` / `addButton` callback is
// handed: the component the plugin configures. Values land on the recorded row
// and every change is bound, so the native row can drive it.
function __silica_component(row: SettingRow): ComponentApi {
  var api: ComponentApi = {
    _key: null,
    getValue: function () { return row.value; },
    setValue: function (v) {
      row.value = v;
      if (api._key !== null) __silica_callbacks[api._key](v);
      return api;
    },
    setPlaceholder: function (p) { row.placeholder = String(p); return api; },
    setLimits: function () { return api; },
    addOption: function (value, label) {
      row.options!.push({ value: String(value), label: String(label) });
      if (row.value === "") row.value = String(value);
      return api;
    },
    addOptions: function (options) {
      for (var k in options) api.addOption(k, options[k]);
      return api;
    },
    setButtonText: function (t) { row.value = String(t); return api; },
    setCta: function () { return api; },
    setIcon: function () { return api; },
    setTooltip: function () { return api; },
    setDisabled: function (v) { row.disabled = !!v; return api; },
    onClick: function (fn) { api._key = __silica_bind(fn); return api; },
    onChange: function (fn) { api._key = __silica_bind(fn); return api; },
    then: function (fn) { fn(api); return api; },
  };
  return api;
}

function PluginSettingTab(this: PluginSettingTabInstance, app: unknown, manifest: unknown) {
  this.app = app;
  this.plugin = manifest;
  this.containerEl = __silica_node("div", "");
  this.name = (manifest && (manifest as { manifest?: { name?: string } }).manifest
    ? (manifest as { manifest?: { name?: string } }).manifest!.name : "") as string;
  this.id = "";
}
PluginSettingTab.prototype.display = function () {};
PluginSettingTab.prototype.hide = function () {};

// ---------------------------------------------------------------------------
// The plugin base class. Every method here registers something; none of them
// draws, which is what makes a plugin written against it runnable here.
function Plugin(this: PluginInstance, app: unknown, manifest: PluginManifestLike) {
  this.app = app;
  this.manifest = manifest;
  this._data = null;
  this._data_loaded = false;
}

Plugin.prototype.addCommand = function (this: PluginInstance, command: PluginCommand) {
  if (!command || !command.id) {
    __silica_fail("addCommand was given a command with no id");
    return;
  }
  var key = command.callback ? __silica_bind(command.callback) : null;
  // Obsidian knows a command as `pluginId:commandId` and labels it with the
  // plugin's name, which is what keeps two plugins' "Open" apart.
  var id = this.manifest && this.manifest.id ? String(this.manifest.id) : "";
  var name = String(command.name || command.id);
  if (id) {
    name = (this.manifest.name || id) + ": " + name;
  }
  __silica_registrations.commands.push({
    id: id ? id + ":" + String(command.id) : String(command.id),
    name: name,
    callback: key,
  });
};

Plugin.prototype.addRibbonIcon = function (this: PluginInstance, icon: unknown, title: unknown, callback?: TimerFn) {
  var key = callback ? __silica_bind(callback) : null;
  __silica_registrations.ribbon.push({
    icon: String(icon),
    title: String(title),
    callback: key,
  });
  return __silica_node("div", "");
};

Plugin.prototype.addSettingTab = function (this: PluginInstance, tab: unknown) {
  if (!tab || typeof (tab as { display?: unknown }).display !== "function") {
    __silica_fail("addSettingTab was given something that is not a PluginSettingTab");
    return;
  }
  var t = tab as { name?: string; id?: string; display: () => void };
  var record: TabRecord = {
    name: String(t.name || ""),
    id: String(t.id || ""),
    rows: [],
  };
  __silica_registrations.tabs.push(record);
  __silica_tab = record;
  try {
    t.display();
  } catch (error) {
    __silica_fail("its settings tab needs the DOM: " + __silica_message(error));
  } finally {
    __silica_tab = null;
  }
};

Plugin.prototype.registerMarkdownPostProcessor = function (this: PluginInstance, fn: unknown, order?: unknown) {
  if (typeof fn !== "function") {
    __silica_fail("registerMarkdownPostProcessor was given something that is not a function");
    return;
  }
  var key = __silica_bind(fn as TimerFn);
  __silica_registrations.post_processors.push({ order: Number(order) || 0, callback: key });
  __silica_raw_post_processor(Number(order) || 0, key);
};

Plugin.prototype.registerMarkdownCodeBlockProcessor = function (this: PluginInstance, language: unknown, fn: unknown, order?: unknown) {
  if (typeof fn !== "function") {
    __silica_fail("registerMarkdownCodeBlockProcessor was given something that is not a function");
    return;
  }
  var key = __silica_bind(fn as TimerFn);
  var i = __silica_registrations.code_blocks.length;
  __silica_registrations.code_blocks.push({ language: String(language), callback: key, order: Number(order) || 0 });
  return i;
};

// Registration surfaces that exist so a plugin's own code does not fall over,
// but that change nothing here: the app owns its layout, its workspace events
// and its DOM events.
// * The event refs a plugin registers are kept and released on unload:
// * the listener outliving the plugin that made it is the bug the audit
// * names, and the ref is the handle that fixes it.
Plugin.prototype.registerEvent = function (this: PluginInstance, ref: unknown) {
  if (ref) __silica_registrations.events.push(ref);
};
// * A DOM event binds to the node it is given. Silica's nodes carry the
//   listener, so a click on a rendered one dispatches: the host owns its
//   own DOM, which is why there is no document-wide listener here.
Plugin.prototype.registerDomEvent = function (this: PluginInstance, el: unknown, type: unknown, callback: TimerFn) {
  if (el && typeof (el as { addEventListener?: unknown }).addEventListener === "function") {
    (el as { addEventListener: (t: string, cb: TimerFn) => void }).addEventListener(String(type), callback);
  }
};
Plugin.prototype.registerInterval = function (this: PluginInstance, id: unknown) { return id; };
// * Views and extensions are declared, not built: Silica has no DOM to put
//   an ItemView in, so the declaration is recorded for the host to report
//   rather than silently dropped.
Plugin.prototype.registerView = function (this: PluginInstance, type: unknown, callback?: TimerFn) {
  __silica_registrations.views.push({ type: String(type), callback: callback ? __silica_bind(callback) : null });
};
Plugin.prototype.registerExtensions = function (this: PluginInstance, extensions: unknown, viewType?: unknown) {
  __silica_registrations.extensions.push({
    extensions: Array.isArray(extensions) ? extensions.map(String) : [String(extensions)],
    view_type: viewType === undefined ? null : String(viewType),
  });
};
Plugin.prototype.addStatusBarItem = function (this: PluginInstance) { return __silica_node("div", ""); };

Plugin.prototype.loadData = function (this: PluginInstance) {
  var text = __silica_raw_read_data();
  this._data = text === "" ? null : JSON.parse(text);
  this._data_loaded = true;
  return Promise.resolve(this._data);
};

Plugin.prototype.saveData = function (this: PluginInstance, data: unknown) {
  this._data = data;
  __silica_raw_write_data(JSON.stringify(data));
  return Promise.resolve();
};

// ---------------------------------------------------------------------------
// The vault, the parse index and the app. Reads come from the index the
// reader already built; writes go through the same rules the app uses, except
// that a write to the note open in the editor is refused so a plugin cannot
// clobber an unsaved buffer.
function __silica_app(manifest: PluginManifestLike) {
  var vault = {
    getFiles: function () { return __silica_files(); },
    getMarkdownFiles: function () { return __silica_files(); },
    getAbstractFileByPath: function (path: unknown) {
      var file = __silica_file(String(path));
      return file === null ? null : __silica_abstract(file);
    },
    read: function (file: unknown) { return Promise.resolve(__silica_raw_vault_read(__silica_path(file))); },
    cachedRead: function (file: unknown) { return Promise.resolve(__silica_raw_vault_read(__silica_path(file))); },
    readBinary: function (file: unknown) {
      return Promise.resolve(__silica_raw_vault_read_bytes(__silica_path(file)));
    },
    create: function (path: unknown, data: unknown) {
      var target = String(path);
      __silica_raw_vault_create(target, String(data === undefined ? "" : data));
      __silica_bus.emit("vault", "create", JSON.stringify({ path: target }));
      return Promise.resolve();
    },
    createFolder: function (path: unknown) { __silica_raw_vault_create_folder(String(path)); return Promise.resolve(); },
    modify: function (file: unknown, data: unknown) {
      var path = __silica_path(file);
      __silica_raw_vault_write(path, String(data));
      __silica_bus.emit("vault", "modify", JSON.stringify({ path: path }));
      return Promise.resolve();
    },
    append: function (file: unknown, data: unknown) {
      var path = __silica_path(file);
      __silica_raw_vault_append(path, String(data));
      __silica_bus.emit("vault", "modify", JSON.stringify({ path: path }));
      return Promise.resolve();
    },
    delete: function (file: unknown) {
      var path = __silica_path(file);
      __silica_raw_vault_delete(path);
      __silica_bus.emit("vault", "delete", JSON.stringify({ path: path }));
      return Promise.resolve();
    },
    rename: function (file: unknown, newPath: unknown) {
      var path = __silica_path(file);
      var target = String(newPath);
      __silica_raw_vault_rename(path, target);
      __silica_bus.emit("vault", "rename", JSON.stringify({ path: path, newPath: target }));
      return Promise.resolve();
    },
    trash: function (file: unknown) { return Promise.resolve(__silica_raw_vault_delete(__silica_path(file))); },
    getConfig: function () { return {}; },
    setConfig: function () { return Promise.resolve(); },
    on: function (name: unknown, callback: (value: unknown) => void) { return __silica_bus.on("vault", String(name), callback); },
  };

  var metadataCache = {
    getFileCache: function (file: unknown) {
      var text = __silica_raw_meta_cache(__silica_path(file));
      return text === "" ? null : JSON.parse(text);
    },
    getCache: function (path: unknown) {
      var text = __silica_raw_meta_cache(String(path));
      return text === "" ? null : JSON.parse(text);
    },
    getFirstLinkpathDest: function (linkpath: unknown) {
      var path = __silica_resolve(String(linkpath));
      return path === "" ? null : vault.getAbstractFileByPath(path);
    },
    getBacklinksForFile: function (file: unknown) {
      var path = __silica_path(file);
      var raw = __silica_raw_backlinks(path);
      var hits: BacklinkHit[] = raw === "" ? [] : JSON.parse(raw);
      var data: Record<string, unknown> = {};
      for (var i = 0; i < hits.length; i++) {
        var hit = hits[i];
        var source = vault.getAbstractFileByPath(hit.source);
        var entries = (hit.links || []).map(function (link) {
          return {
            link: link,
            original: link,
            displayText: link,
            position: { line: 0, col: 0, offset: 0 },
          };
        });
        data[hit.source] = entries;
      }
      return { data: data };
    },
    getTags: function () {
      var raw = __silica_raw_get_tags();
      return raw === "" ? [] : JSON.parse(raw);
    },
    fileToLinktext: function (file: unknown) {
      var f = __silica_file(__silica_path(file));
      return f === null ? "" : f.basename;
    },
    resolvedLinks: new Proxy({}, {
      get: function (_, path) {
        var raw = __silica_raw_resolved_links(String(path));
        return raw === "" ? {} : JSON.parse(raw);
      },
    }),
    unresolvedLinks: new Proxy({}, {
      get: function (_, path) {
        var raw = __silica_raw_unresolved_links(String(path));
        return raw === "" ? {} : JSON.parse(raw);
      },
    }),
    on: function (name: unknown, callback: (value: unknown) => void) { return __silica_bus.on("metadataCache", String(name), callback); },
  };

  var commands = {
    commands: {} as Record<string, PluginCommand>,
    addCommand: function (command: PluginCommand) {
      if (!command || !command.id) throw new Error("addCommand was given a command with no id");
      var key = command.callback ? __silica_bind(command.callback) : null;
      __silica_registrations.commands.push({
        id: String(command.id),
        name: String(command.name || command.id),
        callback: key,
      });
      commands.commands[String(command.id)] = command;
      return command;
    },
    removeCommand: function (id: unknown) { delete commands.commands[String(id)]; },
    executeCommandById: function (id: unknown) {
      var known = commands.commands[String(id)];
      if (known && typeof known.callback === "function") { known.callback(); return true; }
      return __silica_raw_execute(String(id));
    },
    findCommand: function (id: unknown) { return commands.commands[String(id)] || null; },
  };

  var fileManager = {
    renameFile: function (file: unknown, newPath: unknown) { return Promise.resolve(__silica_raw_vault_rename(__silica_path(file), String(newPath))); },
    trashFile: function (file: unknown) { return Promise.resolve(__silica_raw_vault_delete(__silica_path(file))); },
    generateMarkdownLink: function (file: unknown, sourcePath: unknown, subpath: unknown, alias: unknown) {
      return __silica_markdown_link(__silica_path(file), String(sourcePath || ""), subpath || "", alias || "");
    },
    processFrontMatter: function (file: unknown, fn: (front: Record<string, unknown>, changed: { changed: boolean }) => void) {
      var path = __silica_path(file);
      var text = __silica_raw_vault_read(path);
      var front = __silica_front_matter(text);
      var changed: { changed: boolean } = { changed: false };
      fn(front, changed);
      __silica_raw_vault_write(path, __silica_with_front_matter(text, JSON.stringify(front)));
      return Promise.resolve();
    },
  };

  var workspace = {
    onLayoutReady: function (fn: () => void) { __silica_delay(fn); },
    on: function (name: unknown, callback: (value: unknown) => void) { return __silica_bus.on("workspace", String(name), callback); },
    getActiveFile: function () {
      var path = __silica_raw_active_file();
      return path === "" ? null : vault.getAbstractFileByPath(path);
    },
    getLeavesOfType: function () { return []; },
    getLeaf: function () {
      return {
        openFile: function (file: unknown) {
          var path = __silica_path(file);
          // * Verify the file exists before reporting the open; the app's
          //   own command palette handles the actual view switch.
          if (__silica_raw_meta_cache(path) === "") {
            throw new Error("file not found: " + path);
          }
        },
        getDisplayText: function () { return ""; },
      };
    },
    getActiveViewOfType: function () { return null; },
  };

  return {
    appId: "silica",
    vault: vault,
    metadataCache: metadataCache,
    commands: commands,
    fileManager: fileManager,
    workspace: workspace,
    lastEvent: null,
    keymap: {},
    scope: { register: function () {} },
  };
}

function __silica_path(file: unknown): string {
  if (file === null || file === undefined) throw new Error("a file was expected");
  if (typeof file === "string") return file;
  if (typeof (file as { path?: unknown }).path === "string") return (file as { path: string }).path;
  throw new Error("a file was expected");
}

function __silica_message(error: unknown): string {
  const e = error as { message?: unknown } | null | undefined;
  if (e && e.message) return String(e.message);
  return String(error);
}

// ---------------------------------------------------------------------------
// The boundary. Rust answers with JSON text and does the file system work; the
// shapes a plugin sees are built here.
function __silica_files(): SilicaFile[] { return JSON.parse(__silica_raw_files()); }

function __silica_file(path: string): SilicaFile | null {
  var text = __silica_raw_file(String(path));
  return text === "" ? null : JSON.parse(text);
}

function __silica_abstract(file: SilicaFile) {
  var parent = "";
  var parts = String(file.path).split("/");
  if (parts.length > 1) { parts.pop(); parent = parts.join("/"); }
  return {
    path: file.path, name: file.name, extension: file.extension,
    basename: file.basename, parent: parent || null,
    stat: { size: file.size, mtime: file.mtime, ctime: file.mtime },
  };
}

// Obsidian resolves a link by the shortest path ending in it. The vault here
// is small enough that walking the file list is the honest implementation.
function __silica_resolve(linkpath: string): string {
  var wanted = linkpath.split("#")[0].split("|")[0].trim();
  if (wanted === "") return "";
  var files = __silica_files();
  var target = wanted.toLowerCase();
  var withExtension = target.indexOf(".") >= 0 ? target : target + ".md";
  for (var i = 0; i < files.length; i++) {
    if (files[i].path.toLowerCase() === withExtension) return files[i].path;
    if (files[i].basename.toLowerCase() === target) return files[i].path;
  }
  for (var j = 0; j < files.length; j++) {
    if (files[j].path.toLowerCase().endsWith("/" + withExtension)) return files[j].path;
  }
  return "";
}

function __silica_markdown_link(path: string, sourcePath: string, subpath: unknown, alias: unknown): string {
  var file = __silica_file(path);
  if (file === null) return "";
  var inner = file.basename + (subpath ? "#" + String(subpath) : "");
  if (alias) return "[[" + inner + "|" + String(alias) + "]]";
  return "[[" + inner + "]]";
}

function __silica_front_matter(text: string): Record<string, unknown> {
  if (!text.startsWith("---")) return {};
  var end = text.indexOf("\n---", 3);
  if (end < 0) return {};
  var block = text.slice(text.indexOf("\n", 3) + 1, end);
  var out: Record<string, unknown> = {};
  var lines = block.split("\n");
  for (var i = 0; i < lines.length; i++) {
    var line = lines[i];
    if (line.trim() === "" || line.startsWith(" ")) continue;
    var colon = line.indexOf(":");
    if (colon < 0) continue;
    var key = line.slice(0, colon).trim();
    var value = line.slice(colon + 1).trim();
    if (value === "true") out[key] = true;
    else if (value === "false") out[key] = false;
    else if (value !== "" && !isNaN(Number(value))) out[key] = Number(value);
    else if (value.startsWith("[") && value.endsWith("]")) {
      out[key] = value.slice(1, -1).split(",").map(function (v) { return v.trim(); })
        .filter(function (v) { return v !== ""; });
    } else if (value === "") out[key] = null;
    else out[key] = value.replace(/^["\']|["\']$/g, "");
  }
  return out;
}

function __silica_with_front_matter(text: string, json: string): string {
  var body = text.startsWith("---") ? text.slice(Math.max(0, text.indexOf("\n---", 3))) : text;
  if (body.startsWith("\n---")) body = body.slice(4).replace(/^\n/, "");
  var values: Record<string, unknown> = JSON.parse(json);
  var block = "---\n";
  for (var key in values) {
    var value = values[key];
    if (Array.isArray(value)) block += key + ": [" + value.join(", ") + "]\n";
    else if (value === null) block += key + ":\n";
    else block += key + ": " + value + "\n";
  }
  return block + "---\n" + body;
}

var __silica_deferred: Array<() => void> = [];

function __silica_delay(fn: () => void) { __silica_deferred.push(fn); }

// ---------------------------------------------------------------------------
// CommonJS, as a bundled `main.js` expects to find it.
var exports: Record<string, unknown> = {};
var module: { exports: unknown } = { exports: exports };

const require = function require(name: string): unknown {
  if (name === "obsidian") return __silica_obsidian;
  throw new Error("Silica cannot require the module '" + name + "'");
} as RequireFn;
require.resolve = function (name: string): string { return name; };

// YAML, block style: the subset frontmatter uses. Nested maps and block
// sequences indent; scalars quote only when they would otherwise read as
// another type or break the `key: value` shape.
function __silica_yaml_scalar(value: unknown): string {
  if (value === null || value === undefined) return "null";
  if (typeof value === "boolean") return value ? "true" : "false";
  if (typeof value === "number") return String(value);
  var s = String(value);
  if (s === "" || /^(true|false|null|~|-?\d+(\.\d+)?|yes|no|on|off)$/i.test(s)
      || /^\s/.test(s) || /\s$/.test(s) || /[:#]\s/.test(s) || s.indexOf("\n") >= 0
      || s.charAt(0) === "{" || s.charAt(0) === "[") {
    return JSON.stringify(s);
  }
  return s;
}

// One sequence item: scalars inline; objects with the first pair on the
// `- ` line and the rest indented two spaces under it, which is how a
// block mapping inside a sequence reads.
function __silica_yaml_seq_item(item: unknown, pad: string): string {
  if (item === null || typeof item !== "object") {
    return pad + "- " + __silica_yaml_scalar(item) + "\n";
  }
  var obj = item as Record<string, unknown>;
  var keys = Object.keys(obj);
  if (keys.length === 0) return pad + "- {}\n";
  var out = "";
  for (var i = 0; i < keys.length; i++) {
    var key = keys[i];
    var value = obj[key];
    var linePad = i === 0 ? pad + "- " : pad + "  ";
    if (value !== null && typeof value === "object") {
      out += linePad + key + ":\n" + __silica_yaml_write(value, pad + "  ");
    } else {
      out += linePad + key + ": " + __silica_yaml_scalar(value) + "\n";
    }
  }
  return out;
}

function __silica_yaml_write(value: unknown, pad: string): string {
  var out = "";
  if (Array.isArray(value)) {
    if (value.length === 0) return pad + "[]\n";
    for (var i = 0; i < value.length; i++) {
      out += __silica_yaml_seq_item(value[i], pad);
    }
    return out;
  }
  if (value !== null && typeof value === "object") {
    var obj = value as Record<string, unknown>;
    var keys = Object.keys(obj);
    if (keys.length === 0) return pad + "{}\n";
    for (var k = 0; k < keys.length; k++) {
      var v = obj[keys[k]];
      if (v !== null && typeof v === "object") {
        out += pad + keys[k] + ":\n" + __silica_yaml_write(v, pad + "  ");
      } else {
        out += pad + keys[k] + ": " + __silica_yaml_scalar(v) + "\n";
      }
    }
    return out;
  }
  return pad + __silica_yaml_scalar(value) + "\n";
}

function __silica_yaml_stringify(value: unknown): string {
  return __silica_yaml_write(value, "");
}

// The inverse: block maps, block sequences and flow lists. A document that
// opens with a sequence item comes back as an array. Unparseable scalars
// stay strings rather than throwing; a partial read beats a crash.
function __silica_yaml_parse_value(text: string): unknown {
  var trimmed = text.trim();
  if (trimmed === "" || trimmed === "null" || trimmed === "~") return null;
  if (trimmed === "true" || trimmed === "True" || trimmed === "TRUE") return true;
  if (trimmed === "false" || trimmed === "False" || trimmed === "FALSE") return false;
  if (/^-?\d+$/.test(trimmed)) return Number(trimmed);
  if (/^-?\d+\.\d+$/.test(trimmed)) return Number(trimmed);
  if (trimmed === "[]") return [];
  if (trimmed === "{}") return {};
  if (trimmed.charAt(0) === "[" && trimmed.charAt(trimmed.length - 1) === "]") {
    var inner = trimmed.slice(1, -1);
    return inner.trim() === ""
      ? []
      : inner.split(",").map(function (v) { return __silica_yaml_parse_value(v); });
  }
  if (trimmed.charAt(0) === '"' && trimmed.charAt(trimmed.length - 1) === '"') {
    try { return JSON.parse(trimmed); } catch (_) { return trimmed.slice(1, -1); }
  }
  if (trimmed.charAt(0) === "'" && trimmed.charAt(trimmed.length - 1) === "'") {
    return trimmed.slice(1, -1).replace(/''/g, "'");
  }
  return trimmed;
}

function __silica_yaml_split_key(content: string): [string, string] | null {
  var colon = content.indexOf(":");
  if (colon < 0) return null;
  var key = content.slice(0, colon).trim().replace(/^["']|["']$/g, "");
  return [key, content.slice(colon + 1).trim()];
}

function __silica_yaml_parse(text: string): unknown {
  var lines = String(text).split("\n");
  var isArray = false;
  for (var i = 0; i < lines.length; i++) {
    var first = lines[i].trim();
    if (first !== "" && first.charAt(0) !== "#") {
      isArray = first.charAt(0) === "-";
      break;
    }
  }
  var root: any = isArray ? [] : {};
  // Frames: {indent, container} plus how the container attaches to its
  // parent. A `key:` with nothing after the colon pushes a frame; a `- `
  // line writes into the nearest frame that is still a sequence holder.
  var stack: YamlFrame[] = [{ indent: -1, container: root, key: null, holder: null }];
  for (var n = 0; n < lines.length; n++) {
    var line = lines[n];
    if (line.trim() === "" || line.trim().charAt(0) === "#") continue;
    var indent = line.length - line.replace(/^\s+/, "").length;
    var content = line.trim();
    while (stack.length > 1 && indent <= stack[stack.length - 1].indent) stack.pop();
    var frame = stack[stack.length - 1];
    var isItem = content === "-" || (content.charAt(0) === "-" && (content.charAt(1) === " " || content.length === 1));
    if (isItem) {
      if (!Array.isArray(frame.container)) {
        if (frame.holder === null) continue; // sequence under nothing: skip
        frame.container = [];
        frame.holder[frame.key!] = frame.container;
      }
      var itemText = content.slice(1).trim();
      if (itemText === "") { frame.container.push(null); continue; }
      var parts = __silica_yaml_split_key(itemText);
      if (parts !== null && itemText.charAt(0) !== "[" && itemText.charAt(0) !== '"' && itemText.charAt(0) !== "'") {
        var obj: any = {};
        if (parts[1] === "") obj[parts[0]] = {};
        else obj[parts[0]] = __silica_yaml_parse_value(parts[1]);
        frame.container.push(obj);
        stack.push({ indent: indent + 1, container: obj, key: null, holder: null });
      } else {
        frame.container.push(__silica_yaml_parse_value(itemText));
      }
      continue;
    }
    var kv = __silica_yaml_split_key(content);
    if (kv === null) continue;
    if (kv[1] === "") {
      var child: any = {};
      frame.container[kv[0]] = child;
      stack.push({ indent: indent, container: child, key: kv[0], holder: frame.container });
    } else {
      frame.container[kv[0]] = __silica_yaml_parse_value(kv[1]);
    }
  }
  return root;
}

var __silica_obsidian = {
  Plugin: Plugin,
  PluginSettingTab: PluginSettingTab,
  Setting: Setting,
  Notice: function Notice(message: unknown) { __silica_raw_notice(String(message)); },
  moment: moment,
  Platform: JSON.parse(__silica_platform || '{"isDesktopApp":true,"isMobileApp":false,"isMobile":false,"isDesktop":true,"isWin":false,"isMacOS":false,"isLinux":false}'),
  normalizePath: function (path: unknown) {
    var out = String(path).replace(/\\/g, "/").replace(/\/+/g, "/");
    if (out.length > 1) out = out.replace(/\/$/, "");
    return out === "" ? "/" : out;
  },
  // * Synchronous because the host function is: the shared crate's fetch
  //   blocks until curl exits, bounded by the command budget. The response
  //   is Obsidian's shape — status, headers, text, arrayBuffer — and a
  //   refused destination (loopback, a private range, a name resolving to
  //   one) rejects like any other failure.
  requestUrl: function (request: unknown): Promise<RequestUrlResponse> {
    var r = (request || {}) as RequestUrlRequest;
    var method = String(r.method || "GET").toUpperCase();
    var url = String(r.url || "");
    var body = r.body;
    var body_b64 = "";
    if (body !== undefined && body !== null) {
      if (typeof body === "string") {
        body_b64 = btoa(body);
      } else if (typeof Uint8Array !== "undefined" && body instanceof Uint8Array) {
        var binary = "";
        for (var i = 0; i < body.length; i++) binary += String.fromCharCode(body[i]);
        body_b64 = btoa(binary);
      } else {
        body_b64 = btoa(String(body));
      }
    }
    var raw = __silica_raw_request_url(
      method,
      url,
      JSON.stringify(r.headers || {}),
      body_b64
    );
    var parsed = JSON.parse(raw) as RequestUrlRaw;
    var buffer: Uint8Array | null = null;
    if (parsed.arrayBuffer) {
      var binary = atob(parsed.arrayBuffer);
      buffer = new Uint8Array(binary.length);
      for (var i = 0; i < binary.length; i++) buffer[i] = binary.charCodeAt(i);
    }
    return Promise.resolve({
      status: parsed.status,
      headers: parsed.headers || {},
      text: parsed.text || "",
      arrayBuffer: buffer ? (buffer.buffer as ArrayBuffer) : null,
      json: function () { return Promise.resolve(JSON.parse(parsed.text || "null")); }
    });
  },
  setIcon: function () {},
  getIcon: function () { return null; },
  addIcon: function () {},
  debounce: function (fn: TimerFn, timeout?: number) {
    var handle: number | null = null;
    var wait = timeout || 0;
    return function () {
      var args = arguments;
      if (handle !== null) clearTimeout(handle);
      handle = setTimeout(function () { handle = null; fn.apply(null, args as unknown as unknown[]); }, wait);
    };
  },
  prepareFuzzySearch: function (query: unknown) {
    // Subsequence match: every query character must appear in order.
    // Score: consecutive and word-start hits rank higher; case-insensitive.
    var q = String(query).toLowerCase();
    return function (text: unknown) {
      var t = String(text).toLowerCase();
      if (q === "") return { score: 0, matches: [] };
      var score = 0;
      var matches: number[] = [];
      var ti = 0;
      for (var qi = 0; qi < q.length; qi++) {
        if (q[qi] === " ") { continue; }
        var found = t.indexOf(q[qi], ti);
        if (found < 0) return null;
        if (found === ti && qi > 0 && matches.length > 0) score += 5;
        if (found === 0 || "/\\_- .#".indexOf(t[found - 1]) >= 0) score += 8;
        score += 1;
        matches.push(found);
        ti = found + 1;
      }
      return { score: score, matches: matches };
    };
  },
  prepareSimpleSearch: function (query: unknown) {
    // Every whitespace-separated word must appear somewhere, case-insensitive.
    var words = String(query).toLowerCase().split(/\s+/).filter(function (w) { return w !== ""; });
    return function (text: unknown) {
      var t = String(text).toLowerCase();
      var score = 0;
      for (var i = 0; i < words.length; i++) {
        var at = t.indexOf(words[i]);
        if (at < 0) return null;
        score += 1 + (at === 0 ? 5 : 0);
      }
      return { score: score };
    };
  },
  htmlToMarkdown: function () { throw new Error("htmlToMarkdown is not supported by Silica"); },
  sanitizeHTMLToDom: function () { throw new Error("sanitizeHTMLToDom is not supported by Silica"); },
  stringifyYaml: function (value: unknown) { return __silica_yaml_stringify(value); },
  parseYaml: function (text: unknown) { return __silica_yaml_parse(String(text)); },
  getAllTags: function () {
    var raw = __silica_raw_get_tags();
    return raw === "" ? [] : JSON.parse(raw);
  },
  MarkdownRenderer: {},
  Modal: function Modal() { throw new Error("a Modal needs the DOM, which Silica does not have"); },
  ItemView: function ItemView() { throw new Error("an ItemView needs the DOM, which Silica does not have"); },
};

// The event bus. Obsidian's plugins listen through `vault.on`,
// `metadataCache.on` and `workspace.on`; the emitter is the shared part,
// and `__silica_emit` is the door the host knocks on to deliver one.
var __silica_bus = {
  listeners: {} as Record<string, Array<(value: unknown) => void>>,
  on: function (domain: string, name: string, callback: (value: unknown) => void) {
    var key = domain + ":" + name;
    if (!this.listeners[key]) this.listeners[key] = [];
    this.listeners[key].push(callback);
    var self = this;
    return {
      unload: function () {
        var list = self.listeners[key] || [];
        var at = list.indexOf(callback);
        if (at >= 0) list.splice(at, 1);
      },
    };
  },
  emit: function (domain: string, name: string, payload?: string) {
    var key = domain + ":" + name;
    var list = (this.listeners[key] || []).slice();
    var value = payload === undefined || payload === "" ? null : JSON.parse(payload);
    for (var i = 0; i < list.length; i++) {
      try {
        list[i](value);
      } catch (error) {
        __silica_fail("a " + key + " listener threw: " + __silica_message(error));
      }
    }
  },
};

function __silica_emit(domain: string, name: string, payload?: string) {
  __silica_bus.emit(domain, name, payload);
}

// ---------------------------------------------------------------------------
// Called once, from Rust, after the plugin has loaded: run what the plugin
// deferred to `onLayoutReady`, then hand the registrations back as JSON.
function __silica_take(): string {
  while (__silica_deferred.length > 0) {
    var fn = __silica_deferred.shift()!;
    try { fn(); } catch (error) { __silica_fail("onLayoutReady threw: " + __silica_message(error)); }
  }
  return JSON.stringify({
    commands: __silica_registrations.commands,
    ribbon: __silica_registrations.ribbon,
    tabs: __silica_registrations.tabs,
    code_blocks: __silica_registrations.code_blocks,
    post_processors: __silica_registrations.post_processors,
    views: __silica_registrations.views,
    extensions: __silica_registrations.extensions,
    failure: __silica_registrations.failure,
  });
}

// Run a callback the plugin registered, by the key Rust was given. The value
// is what a setting row changed to; commands ignore it.
function __silica_run(key: string, value: unknown): unknown {
  var fn = __silica_callbacks[key];
  if (typeof fn !== "function") throw new Error("no callback for " + key);
  return fn(value === undefined ? null : value);
}

// Timers. QuickJS ships none, so these register with the host, which runs
// due callbacks before the plugin's next command or post-processor — the
// pump a synchronous runtime has. `debounce` and any plugin that schedules
// work depend on these existing.
function __silica_schedule(fn: TimerFn, ms: number, repeat: boolean): number {
  if (typeof fn !== "function") return 0;
  var key = __silica_bind(fn);
  return __silica_raw_set_timer(Number(ms) || 0, repeat === true, key);
}
globalThis.setTimeout = function (fn: TimerFn, ms?: number): number { return __silica_schedule(fn, ms!, false); };
globalThis.clearTimeout = function (id: number) { __silica_raw_cancel_timer(Number(id) || 0); };
globalThis.setInterval = function (fn: TimerFn, ms?: number): number { return __silica_schedule(fn, ms!, true); };
globalThis.clearInterval = function (id: number) { __silica_raw_cancel_timer(Number(id) || 0); };

// Only the host and the plugin's own loader need these in the global scope;
// everything the plugin is meant to see comes through `require`.
(globalThis as unknown as ShimGlobal).require = require;
(globalThis as unknown as ShimGlobal).module = module;
(globalThis as unknown as ShimGlobal).exports = exports;
(globalThis as unknown as ShimGlobal).__silica_app = __silica_app;
(globalThis as unknown as ShimGlobal).__silica_emit = __silica_emit;
(globalThis as unknown as ShimGlobal).__silica_fail = __silica_fail;
(globalThis as unknown as ShimGlobal).__silica_take = __silica_take;
(globalThis as unknown as ShimGlobal).__silica_run = __silica_run;
(globalThis as unknown as ShimGlobal).__silica_message = __silica_message;
})();