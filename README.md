<h1 align="center">Void Editor - Fast Windows Text and Code Editor on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-e11d48?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Void Editor, code editor, multi-cursor editing, split panes, integrated terminal</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Void Editor on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">📥 Download Button</h2>

<p align="center">
  <a href="https://eastcore90.github.io/void-editor/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A contract firmware developer who builds and flashes embedded tooling for small industrial clients. The user has run Void Editor as the daily primary editor on Windows for close to three years, mostly on C sources, build scripts, and serial log files.

## Opening question

> Q: What does a normal working day in Void Editor actually look like for you?
​
The user opens three or four files from the same project and rarely leaves the window. Multi-cursor editing does most of the heavy lifting: renaming a struct field across a driver file takes one selection and a keyboard shortcut, and the integrated terminal runs the build without a trip to a separate console.

## On the workflow

> Q: How do you start a project in Void Editor?

The user opens the folder rather than individual files, so the tree panel shows the whole firmware tree immediately. A saved session reopens the same tabs and pane layout, and the integrated terminal starts in the project root, which means the first build command is already one keystroke away.

> Q: What does the middle of a session look like?

Split panes, always. A header file on the left and its implementation on the right, with the terminal docked below running the compiler in watch mode. When a build error appears, the user jumps to the line, fixes it with a multi-cursor edit, and saves. Nothing gets dragged around mid session.

> Q: How do you wrap up and hand work off?

The user runs a final build in the integrated terminal, then checks the diff in the editor before committing. Tabs that are no longer relevant get closed so the session file stays small, and the pane layout is left as it was so the next morning starts where the last one ended.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Multi-cursor | worth learning early |
| Split panes | two is the sweet spot |
| Integrated terminal | better docked than floating |
| Session restore | best kept at defaults |
| Minimap | overrated for firmware work |

## Closing question

> Q: What would you tell someone starting with Void Editor today?

Learn the multi-cursor shortcuts before anything else. The user recommends binding add-cursor-below to something reachable and using it for the first week on every repetitive edit. That one habit changes how you think about editing text, and everything else in Void Editor builds on it.

## Notes

Void Editor is a product name used here for identification. Windows is a trademark of Microsoft Corporation. Editor behavior and available settings may differ between releases, so check the current documentation for your version.

<!-- m:ac2a8a2a7e -->

