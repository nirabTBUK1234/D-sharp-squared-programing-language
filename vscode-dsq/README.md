# D#² Language Support

Language support for the D-sharp-squared programming language (`.dsq`) in
Cursor and Visual Studio Code.

## Features

- Syntax highlighting for D#² keywords, strings, numbers, operators, types,
  built-ins, and macros
- Autocomplete suggestions for keywords, built-ins, standard module members,
  and user-defined functions discovered in workspace `.dsq` files
- Snippets for functions, control flow, tests, structs, error handling, and
  formatted output
- `#` comments, bracket matching, and automatic closing pairs

The extension provides editor suggestions and syntax support; it does not
provide static diagnostics, go-to-definition, or a language server.

## Use

Open a `.dsq` file. Cursor and VS Code select the D#² language mode
automatically. User-defined functions in workspace `.dsq` files are picked up
for suggestions as you type. Use **Ctrl+Space** to request suggestions
manually.

## Install a local build

From the project root, run **Ctrl+Shift+P → Extensions: Install from VSIX…**
and select the generated `.vsix` file, then reload the editor.

## Language documentation

See the [D#² project README](https://github.com/nirabTBUK1234/D-sharp-squared-programing-language#readme).
