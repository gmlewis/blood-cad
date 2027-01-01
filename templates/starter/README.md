# cad-starter

A starter Blood design package: one rounded 80 x 50 mm plate (6 mm corner radius, 12 mm
center bore, four 5.4 mm bolt holes on a 30 mm bolt circle, 8 mm thick) and a 20 mm OD /
12 mm ID spacer ring seated on it through a named mate, run through the shared `cadcli`
command-line runner.

## Quick start

```sh
blood run cad_starter.main -- --step /tmp/starter.step
blood run cad_starter.main --                     # STEP to stdout
blood run cad_starter.main -- -o /tmp/starter.3mf
blood run cad_starter.main -- --inspect-json      # gmlewis/cad/inspect@1
blood run cad_starter.main -- --help
```

Edit `main.blood` to change the geometry. `scripts/new-example.sh <slug>` copies this
template into `examples/<slug>` with the package renamed and adds it to the workspace.
