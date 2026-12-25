# Credits — ohmyrust

The skill is third-party work under the MIT license (Standard §4.2, §15.3).

- **Upstream:** <https://github.com/agnogad/ohmyrust>
- **Taken from:** <https://github.com/UnbreakableMJ/ohmyrust> at `78782d4efc517cc932921fc3313a1239f5812d09`, `skills/ohmyrust/`
- **Changed here:** fixed review findings in the templates and references; added an order of authority, CLI fallback and CI notes; aligned the panic, error and lint wording; allowed GPL/AGPL in `deny.toml`; added `--locked` to clippy.
- **Changes:** frontmatter gained `license`, `maintainer`, `website` and `metadata`.
  `references/` and `assets/` are unmodified. `agents/` is not carried.

The skill drives the `ohmyrust` command-line tool, which is not part of the bundle.
With Nix: `nix profile install github:Spacecraft-Software/Construct#ohmyrust-cli`.

## Upstream license notice

```
MIT License

Copyright (c) 2026 ohmyrust contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
