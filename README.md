# FASDCOMMANDER

A blazing-fast, dual-pane GUI file manager written in Rust. Powered by `egui` and `eframe`, FASDCOMMANDER brings the robust, keyboard-driven workflow of legendary tools like Total Commander and Norton Commander into a fast, lightweight graphical application.

## Features

* **Dual-Pane Layout:** Visual left and right split layout for intuitive file organization and comparison.
* **Multi-Theme Engine:** Includes Light, Dark, Retro *Total Classic (Blue)*, *Total Commander 9.0 (Grey/Blue)*, and *Norton Commander (DOS style)* viewports.
* **Tabbed Browsing:** Open, switch, and close multiple directories within each panel simultaneously.
* **Smart Navigation Integration:** Direct jump capability to recently and frequently used directories.
* **Asynchronous Background Jobs:** File copying, moving, permanent or trash bin deletion, searching, and folder size calculations execute safely on separate worker threads with native UI progress indicators.
* **Built-in Viewers & Editors:** Quick F3 previewer for text, images, and raw hex dumps, alongside an F4 text editor with modified flag warnings.
* **Batch Operations:** Complex mass renaming using regular expressions or automatic digital counter padding.
* **Folder Compare Tool:** Instant visual highlights of differences between directories.
* **Built-in Checksums:** Fast calculation and clipboard exporting for SHA-256 and MD5 hashes.

## Keybindings

FASDCOMMANDER features comprehensive keyboard integration allowing for an entirely mouse-free workflow.

### Panel & Tab Management

| Key | Action |
| :--- | :--- |
| **Tab** | Switch active focus between Left and Right panels |
| **Ctrl + U** | Swap Left and Right panel locations |
| **Ctrl + T** | Open a new tab in the active panel group |
| **Ctrl + W** | Close the currently selected tab |
| **Alt + F1** | Change disk/mount point drive for the Left panel |
| **Alt + F2** | Change disk/mount point drive for the Right panel |
| **Ctrl + R** | Force refresh file structures on both panels |

### File & Cursor Navigation

| Key | Action |
| :--- | :--- |
| **Up / Down** | Navigate through the active file list |
| **Shift + Up / Down** | Move the cursor and batch-select items simultaneously |
| **Home / End** | Jump immediately to the top or bottom of the file list |
| **Enter** | Enter a directory, run an executable, or open via default system handlers |
| **Backspace** | Navigate up one directory level |
| **Alt + Left** | Step back in directory navigation history |
| **Alt + Right** | Step forward in directory navigation history |
| **Space** | Compute and display the cumulative size of the highlighted directory |
| **Insert** | Toggle single item selection and move the cursor down |
| **Ctrl + [Plus]** | Select all files in the current folder (excluding `..`) |
| **Ctrl + [Minus]** | Deselect all files in the current folder |
| **Escape** | Clear all selections |
| **[Any Character]** | Type any alphanumeric character to activate type-ahead quick search |

### File Operations & Tools

| Key | Action |
| :--- | :--- |
| **F1** | Open the interactive "About" manual and help screen |
| **F2** / **Shift + F6** | Rename the currently highlighted item |
| **F3** | Open the selected file in the built-in Text/Image/Hex viewer |
| **F4** | Open the selected file in the built-in Text editor (**Ctrl + S** inside saves changes) |
| **F5** | Copy selected objects from the active panel to the opposite panel path |
| **F6** | Move selected objects from the active panel to the opposite panel path |
| **F7** | Create a new directory inside the active folder path |
| **F8** / **Delete** | Move selected items into the system trash bin |
| **Shift + F8 / Shift + Del** | Permanently purge selected items bypassing the trash bin |
| **F9** | Open global settings window (switch layout columns, scale fonts, change styling) |
| **Ctrl + N** | Create an empty new file |
| **Ctrl + G** | Go directly to a manual absolute path prompt |
| **Alt + F7** | Launch file search engine throughout the current directory |
| **Ctrl + M** | Open regular-expression based bulk renaming suite |
| **Ctrl + Alt + S** | Compare Left and Right paths and highlight missing/modified files |
| **Ctrl + D** | View bookmark collection manager / Add current path to favorites |
| **Ctrl + 1 ... 9** | Instant-jump to assigned hot-slots |
| **Ctrl + Shift + 1 ... 9**| Map current directory path into specified hot-slot number |
| **Ctrl + MouseWheel** | Scale application font sizes seamlessly on-the-fly |
| **Ctrl + 0** | Reset UI layout scaling back to 100% baseline defaults |
