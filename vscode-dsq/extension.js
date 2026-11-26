const vscode = require("vscode");

const keywords = [
  "as", "break", "continue", "def", "del", "elif", "else", "except",
  "finally", "for", "if", "impl", "import", "in", "lambda", "loop",
  "macro", "raise", "return", "struct", "test", "trait", "try", "while",
];

const types = [
  "Any", "Bool", "Float", "HashMap", "HashSet", "Int", "List", "Matrix",
  "None", "Number", "Range", "Text", "False", "True",
];

const builtins = [
  ["abs", "abs(${1:value})"], ["all", "all(${1:values})"],
  ["any", "any(${1:values})"], ["append", "append(${1:value})"],
  ["assert", "assert(${1:condition})"],
  ["assert_eq", "assert_eq(${1:actual}, ${2:expected})"],
  ["assert_ne", "assert_ne(${1:left}, ${2:right})"],
  ["bool", "bool(${1:value})"], ["dict", "dict(${1:value})"],
  ["eprint", "eprint(${1:value})"], ["eprintln", "eprintln(${1:value})"],
  ["file", "file(${1:path})"], ["float", "float(${1:value})"],
  ["hashSet", "hashSet(${1:values})"], ["int", "int(${1:value})"],
  ["len", "len(${1:value})"], ["list", "list(${1:value})"],
  ["matrix", "matrix(${1:rows})"], ["max", "max(${1:left}, ${2:right})"],
  ["min", "min(${1:left}, ${2:right})"], ["print", "print(${1:value})"],
  ["println", "println(${1:value})"], ["set", "set(${1:values})"],
  ["str", "str(${1:value})"], ["type", "type(${1:value})"],
];

const moduleMembers = {
  gl: ["init", "frame", "close", "poll", "shouldClose", "present", "setTitle", "size", "clearColor", "clear", "viewport", "getError", "getString", "createShader", "createProgram", "useProgram", "createBuffer", "createVertexArray", "drawArrays", "drawElements", "uniform1f", "uniform1i"],
  vk: ["init", "frame", "close", "poll", "shouldClose", "present", "clear", "clearColor", "setTitle", "size", "deviceName", "apiVersion", "waitIdle"],
  time: ["now", "timestamp", "sleep", "measure", "format", "parse"],
  system: ["os", "architecture", "environment", "arguments", "current_dir", "memory_size", "exit"],
};

function completion(label, kind, detail, insertText, sortText) {
  const item = new vscode.CompletionItem(label, kind);
  item.detail = detail;
  if (insertText) item.insertText = new vscode.SnippetString(insertText);
  item.sortText = sortText;
  return item;
}

function functionSnippet(parameters) {
  const args = parameters
    .split(",")
    .map((parameter) => parameter.trim())
    .filter(Boolean)
    .filter((parameter) => parameter !== "self")
    .filter((parameter) => !parameter.includes("="))
    .map((parameter) => parameter.split(/[=:]/, 1)[0].trim())
    .map((name, index) => "${" + (index + 1) + ":" + name + "}");
  return `(${args.join(", ")})`;
}

async function workspaceFunctions(document) {
  const files = await vscode.workspace.findFiles("**/*.dsq", "**/{.git,target,node_modules}/**");
  const functions = [];
  for (const uri of files) {
    let source;
    if (uri.toString() === document.uri.toString()) {
      source = document.getText();
    } else {
      try {
        source = Buffer.from(await vscode.workspace.fs.readFile(uri)).toString("utf8");
      } catch {
        continue;
      }
    }
    const definitionPattern = /^\s*def\s+([A-Za-z_][A-Za-z0-9_]*)(?:\s*<[^>\n]*>)?\s*\(([^)]*)\)/gm;
    for (const match of source.matchAll(definitionPattern)) {
      functions.push({
        name: match[1],
        parameters: match[2],
        file: uri,
        stem: uri.path.split("/").pop().replace(/\.dsq$/i, ""),
      });
    }
  }
  return functions;
}

function importedModuleNames(source) {
  const modules = new Map();
  const importPattern = /^\s*import\s+(?:"([^"]+)"|'([^']+)'|([A-Za-z_][A-Za-z0-9_.]*))(?:\s+as\s+([A-Za-z_][A-Za-z0-9_]*))?/gm;
  for (const match of source.matchAll(importPattern)) {
    const path = match[1] || match[2] || match[3];
    const stem = path.split("/").pop().replace(/\.dsq$/i, "");
    modules.set(match[4] || stem, stem);
  }
  return modules;
}

function activate(context) {
  const provider = vscode.languages.registerCompletionItemProvider("dsq", {
    async provideCompletionItems(document, position) {
      const line = document.lineAt(position).text;
      const beforeCursor = line.slice(0, position.character);
      const functionsInWorkspace = await workspaceFunctions(document);
      const memberMatch = beforeCursor.match(/\b([A-Za-z_][A-Za-z_0-9]*)\s*\.\s*[A-Za-z_0-9]*$/);
      if (memberMatch) {
        const module = memberMatch[1];
        const names = new Set(moduleMembers[module] || []);
        const importedModules = importedModuleNames(document.getText());
        const sourceStem = importedModules.get(module) || module;
        for (const fn of functionsInWorkspace) {
          if (fn.stem === sourceStem) names.add(fn.name);
        }
        return [...names].map((name) => {
          const fn = functionsInWorkspace.find((candidate) =>
            candidate.stem === sourceStem && candidate.name === name);
          return completion(name, vscode.CompletionItemKind.Method,
            fn ? `Function from ${fn.file.path.split("/").pop()}` : `${module}.${name} built-in`,
            fn ? `${name}${functionSnippet(fn.parameters)}` : name, `0-${name}`);
        });
      }

      const items = [];
      const existing = new Set([...keywords, ...types, ...builtins.map(([name]) => name)]);
      for (const word of keywords) {
        items.push(completion(word, vscode.CompletionItemKind.Keyword,
          "D#² keyword", undefined, `1-${word}`));
      }
      for (const name of types) {
        items.push(completion(name, vscode.CompletionItemKind.Class,
          "D#² built-in type or constant", undefined, `2-${name}`));
      }
      for (const [name, snippet] of builtins) {
        items.push(completion(name, vscode.CompletionItemKind.Function,
          "D#² built-in", snippet, `0-${name}`));
      }
      for (const [module, members] of Object.entries(moduleMembers)) {
        items.push(completion(module, vscode.CompletionItemKind.Module,
          `${module} standard module`, `${module}.$0`, `3-${module}`));
        for (const name of members) {
          items.push(completion(`${module}.${name}`, vscode.CompletionItemKind.Method,
            `${module} built-in`, `${module}.${name}($0)`, `4-${module}.${name}`));
        }
      }
      for (const fn of functionsInWorkspace) {
        if (existing.has(fn.name)) continue;
        existing.add(fn.name);
        items.push(completion(fn.name, vscode.CompletionItemKind.Function,
          `Function from ${fn.file.path.split("/").pop()}`,
          `${fn.name}${functionSnippet(fn.parameters)}`, `0-${fn.name}`));
      }
      return items;
    },
  }, ".", "$", "(");
  context.subscriptions.push(provider);
}

function deactivate() {}

module.exports = { activate, deactivate };
