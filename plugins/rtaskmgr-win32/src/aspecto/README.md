# A second look for the task manager

This folder is an optional look for `rtaskmgr-win32`. WinRust's own look stays the default and is not changed. You can use the new look as it
is, or copy it and change it to make your own.

What it adds:

- its own window frame, with the tabs at the top;
- one colour per resource (CPU, memory, disk, network, GPU), in light and dark. The window takes the colour of the column that sorts
  Processes, or of the device open in Performance;
- Processes with a band down the sorted column, and a footer that says what you can do with the selected program;
- Performance with a big number, a drawing of the device built from what it reports, smooth graphs and a view by core;
- the other nine pages keep WinRust's layout and drawing code, with the new font and colours.

Screenshots: `docs/screenshots/taskmgr-look/`. They use sample data. All programs and devices are fictional.

**Version.** This code sits on WinRust `main` at `53063c8a` (26 December 2026), after v0.9.0. The files where it hooks in (see "Where it hooks into WinRust") change often, so expect some work
to bring it to another version.

## Build it and turn it on

From the repository root:

```powershell
cargo build --release -p rtaskmgr-win32
target\release\rtaskmgr-win32.exe
```

Only one task manager runs at a time. If WinRust's is already open or in the tray, quit it first, or the new one just brings it forward.

Turn the look on in the ⋯ menu: **New look**. It changes at once and is remembered. The same entry goes back to the classic look. In
`%APPDATA%\rtaskmgr\settings.ini` it is `look=new` or `look=classic`. With WinRust's Windows 98 style the classic look is always used.

Two environment variables help while you work. Both are ignored when the program runs as administrator:

- `RTASKMGR_SCALE=1.5` shows the window at another scale (1 to 3) without changing Windows;
- `RTASKMGR_LAYOUT_LOG=C:\temp\layout.txt` writes where everything was placed on each frame.

## Map of the module

The names are in Spanish. `aspecto` means "look".

| File | Means | What it does |
|---|---|---|
| `mod.rs` | | what the rest of the program may use, and the switch between looks |
| `colores.rs` | colours | the colour recipe |
| `acomodo.rs` | layout | where everything goes, except the inside of Performance |
| `pestanas.rs` | tabs | which tabs fit, and where the icons and the search field go |
| `rendimiento.rs` | performance | the layout of the Performance page |
| `cuadro.rs` | frame | builds one full frame and copies it to the window. Start reading here |
| `barra.rs` | bar | paints the top bar |
| `procesos.rs` | processes | paints the Processes page |
| `pie.rs` | footer | paints the footer of Processes |
| `tablero.rs` | dashboard | paints the Performance page: list, title, figures |
| `faja.rs` | strip | paints the graphs, the view by core and the memory bar |
| `ficha.rs` | data sheet | chooses what to say about each device, and which drawing it gets |
| `nombres.rs` | names | shortens names: "13th Gen Intel(R) Core(TM) i9-13900K" becomes "CORE i9" and "13900K" |
| `equipo.rs` | machine | which logical processors share a core, and their labels: P, E or LP |
| `objetos/` | objects | the drawings: `cpu`, `mem`, `disco` (disk), `red` (network), `gpu` |
| `dibujante.rs`, `tinta.rs` | drafter, ink | the vector tools the drawings use, their colours and gradients |
| `trazo.rs`, `camino.rs`, `grafica.rs` | stroke, path, graph | smooth shapes, SVG paths and curves |
| `letra.rs`, `cobertura.rs`, `com.rs` | lettering, coverage | text with DirectWrite |
| `iconos.rs`, `programas.rs` | icons, programs | the icons of the interface, and those of the programs |
| `pincel.rs` | brush | what a frame is painted with. It also draws the text and corners of WinRust's own pages |
| `marco.rs` | window frame | the title bar, borders and window buttons |
| `campo.rs` | field | the search field |
| `clic.rs`, `equipos.rs`, `menus.rs` | click, devices, menus | mouse, keyboard and menus |
| `vista.rs` | view | small state kept between window messages |

## Change the colours

Everything is in `colores.rs`. `Tono` is the resource, and `Tono::receta` gives its hue in degrees and how strong the colour is:

```rust
Tono::Cpu => (214.0, 0.95),
Tono::Mem => (266.0, 0.8),
```

`paleta(tono, oscuro)` turns those two numbers, plus light or dark (`oscuro`), into the 22 tones of the window. The ones you will meet most:
`campo` (background), `campo2` (raised background), `tinta` (text), `media` (secondary text), `linea` (lines), `sel` (selected row), `vivo`
(the graph).

Text always has a contrast of at least 4.5 to 1. `legible` takes the colour you ask for and makes it lighter or darker until it reads on every
background you list. Use it for any new text colour. The test `todo_texto_se_lee_sobre_su_fondo` checks every pair in the ten palettes.

The test `las_diez_paletas_son_las_del_diseno` compares the palettes with a fixed table. It guards against changes by accident: when you
change the recipe on purpose, update the table or delete the test.

`tema` hands the same palette to WinRust's own pages, as the `Theme` they already use.

## Change or add a drawing

Each drawing lives in `objetos/` and is painted in units of a 380 × 262 canvas, so it is sharp at any scale. It has two parts:

- `fijo` (fixed): painted once per device, theme and scale, and kept as an image;
- `luces` (lights): what shows live data, painted on a copy of that image when the data changes. Keep it small.

`Dibujante` works much like SVG. Fills and strokes are flat (`Tinta::Lisa`) or gradients (`Tinta::baja` goes from top to bottom):

```rust
d.rect(36.0, 16.0, 308.0, 222.0, 9.0, &Tinta::baja(&[(0.0, p.som), (1.0, p.honda)])); // x, y, width, height, radius
d.camino("M44 230v-16l16 16z", &oro());                                               // fill an SVG path
d.trazo("M44 17h292", 1.5, true, &blanco(0.28));                                      // stroke one, 1.5 wide, round ends
d.en(Matriz::gira(-9.0, 0.0, 0.0), |d| d.circulo(20.0, 20.0, 8.0, &liso(p.vivo)));    // rotate what is inside
```

Paths understand `M L H V C A Z`, in upper and lower case. In `A` the ellipse must be a circle.

To add a drawing: add a variant to `Objeto` in `objetos/mod.rs`, a file with its `fijo` (and `luces` if it has any), and its arms in `caja`
(the area it covers), `fijo`, `luces` and `apagado` (the same object with its data at zero). Then choose it in `ficha.rs`. Add it to `todos()`
in the tests, which check that nothing is cut off at the edges.

The icons of the interface are SVG paths too, in the table in `iconos.rs`.

## Change the layout

`acomodo.rs` fills `Lay`, the same struct WinRust's layout fills, so its mouse, keyboard and menu code keeps working. What WinRust does not
have goes in `Extra`, and every new thing that can be clicked is a `Zona`. Sizes are constants in logical pixels at the top of the file:
`BARRA` (top bar), `CABECERA` (header), `FILA` (row), `PIE` (footer), `ANCHO_MAX` (how wide the content gets).

`rendimiento.rs` does the same for Performance and leaves the result in `Tablero`. Its test `todo_en_su_lugar_en_cualquier_ventana` tries
several window sizes and scales with every device of your machine.

## Where it hooks into WinRust

`cuadro.rs` paints Processes and Performance itself. For the other pages it calls WinRust's `draw_table`, `draw_insights` and
`draw_settings` on the new image. While that happens, `G` (in `ui/canvas.rs`) asks `pincel.rs` to draw its text and round corners. To
redesign one of those pages, give it its own arm in the `match ui.page` of `cuadro.rs`.

The hooks in the existing files are short. While the classic look is on they do nothing, apart from the **New look** entry in the ⋯ menu:

| File | Hook |
|---|---|
| `Cargo.toml` | enables DirectWrite, COM and CPU topology APIs |
| `main.rs` | loads the module, sets the scale and prepares the window |
| `events.rs` | routes window messages and starts the event handlers |
| `app/mouse.rs`, `clicks.rs`, `keyboard.rs`, `navigate.rs`, `menus.rs`, `actions.rs` | what can be clicked, row heights, keys and the ⋯ menu |
| `app/columns.rs` | the first sort of the last column, and "Reset columns" |
| `app/looks.rs` | WinRust repaints only the cells that changed; this look repaints the page |
| `app/layout.rs`, `lifecycle.rs`, `mod.rs` | the search field, the theme and the new fields and actions |
| `draw/mod.rs` | exports the message for an empty table |
| `draw/table.rs` | shares that message, adjusts indentation and skips cell heat colours |
| `ui/canvas.rs` | measures and draws text and draws rounded corners |
| `store.rs` | three settings: `look`, `tone` (the last colour) and `newcolw` (column widths) |

## What it costs

Compared with unchanged `main` at `53063c8a` on one Windows 11 PC (i9-13900K).

Two copies of each build ran side by side on the efficiency cores at idle priority. Other work continued on the PC.
For Processes and Performance we took 12 readings of 15 seconds each. The tray figures come from a separate run that stopped after the tray test.
CPU use is a percentage of one core. The difference is in percentage points, with its standard error.

| View | CPU, main | CPU, new | Difference | Private memory, main | Private memory, new |
|---|---:|---:|---:|---:|---:|
| Tray | 1.34% | 1.32% | −0.02 ± 0.05 | 14.4 MB | 14.5 MB |
| Processes | 8.42% | 7.78% | −0.64 ± 0.11 | 18.0 MB | 17.3 MB |
| Performance | 7.21% | 7.23% | +0.02 ± 0.13 | 17.2 MB | 16.4 MB |

The new look used 0.1 MB more in the tray. CPU use was slightly higher on Performance. The difference was smaller than its standard error.

**Painting time per frame.** Each test covered 200 frames. Values are in milliseconds, in order of median, 95th percentile and maximum.

| View | CPU time, main | CPU time, new | Elapsed time, main | Elapsed time, new |
|---|---|---|---|---|
| Processes, scrolling at 2560 × 1400 | 17.58 / 20.25 / 68.68 | 3.44 / 3.98 / 41.76 | 19.32 / 33.20 / 70.71 | 4.03 / 9.35 / 47.17 |
| Performance at 1100 × 976 | 4.26 / 7.49 / 14.87 | 2.73 / 3.18 / 35.45 | 4.19 / 9.72 / 15.83 | 2.48 / 7.27 / 32.02 |

Both pages had lower medians and 95th percentiles. The slowest Performance frame took longer with the new look on both measures.

**Memory over time.** One copy went through 1,020 rounds of changing pages, devices, themes and window sizes, next to an idle copy. We ran this
once with the new look and once with the classic look of unchanged `main`. Values are private memory in MB, active copy / idle copy.

| Step | New look | Classic look |
|---|---:|---:|
| Just opened | 18.8 / 16.2 | 19.4 / 15.6 |
| After 20 rounds | 23.7 / 16.2 | 19.9 / 15.6 |
| After 520 rounds | 28.0 / 16.2 | 22.2 / 15.9 |
| After 1,020 rounds | 25.2 / 16.4 | 22.7 / 15.9 |
| Both hidden for 60 seconds | 24.8 / 17.3 | 23.4 / 17.0 |

Both looks keep memory after you visit every page. The new one takes about 5 MB in the first rounds and then levels off. We did not
trace what holds it. After hiding the window it held 1.4 MB more than the classic look.

The executable grew by 344,576 bytes, from 2,086,400 to 2,430,976 bytes.

## Limitations

- It was tested on one PC. Not checked by hand: the Windows 11 snap layouts over the maximize button, a maximized window with an auto-hidden
  taskbar, an NPU, and running as administrator.
- Russian, English and German cover every new string. Spanish and Arabic cover all new phrases. Both use English unit labels.
  Arabic also uses “Del”. French, Portuguese, Ukrainian, Japanese, Turkish and both Simplified and Traditional Chinese cover some strings.
  Missing translations fall back to English. As in the classic look, the Arabic layout is not mirrored.
- It needs DirectWrite (part of Windows). If it cannot be loaded, the classic look is used.
- Network use per program needs administrator rights, as in the classic look.
- Going from the new look to the classic one while the window is open leaves 31 pixels less inside, the height of the Windows title bar.
