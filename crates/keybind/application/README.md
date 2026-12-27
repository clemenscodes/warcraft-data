# keybind_application

The use cases of an editor of `CustomKeys.txt`: the grids, the details of a slot, the system hotkeys and
the templates.

`editor::Editor` and `template::gallery::TemplateGallery` are the application services. Each contains a
`Catalog`, and a clone of it costs as little as a clone of the catalog. The custom keys are an argument
of every query, so the services have no state a person changes. Every read model is owned.
`template::generator::TemplateGenerator` composes the default template from the catalog.

It belongs to the layer of the application and has the tags `keybind` and `application`. It declares
the driven ports `template::catalog::TemplateCatalog` and `template::default_text::destination::DefaultTextDestination`. Its tests use the fixtures of
`warcraft_core_catalog` and `keybind_core_slot` and are run by
`cargo nextest run --profile debug -p keybind_application`. The tests over the complete data of the
game are in `keybind_infrastructure_template_catalog_memory`.

## The book

- [The editor](docs/editor/README.md)
- [The grid](docs/grid/README.md)
- [The behavior of a grid](docs/grid/behavior/README.md)
- [The drop](docs/grid/drop/README.md)
- [The query for a drop](docs/grid/drop/query/README.md)
- [The query for a grid](docs/grid/query/README.md)
- [The selection of a slot](docs/grid/selection/README.md)
- [The selection of the tiers](docs/grid/tier/README.md)
- [The tile](docs/grid/tile/README.md)
- [The mark of a tile](docs/grid/tile/mark/README.md)
- [The display of a slot](docs/slot/README.md)
- [The path of an icon](docs/slot/icon/README.md)
- [The detail of a slot](docs/slot/detail/README.md)
- [The query for a detail](docs/slot/detail/query/README.md)
- [The state a detail displays](docs/slot/detail/state/README.md)
- [The levels of a detail](docs/slot/detail/level/README.md)
- [The detail of an off state](docs/slot/detail/off_state/README.md)
- [The detail of a replacement](docs/slot/detail/replacement/README.md)
- [The mark of a detail](docs/slot/detail/mark/README.md)
- [The system hotkeys](docs/system_hotkey/README.md)
- [The query for the system hotkeys](docs/system_hotkey/query/README.md)
- [The view of a system hotkey](docs/system_hotkey/view/README.md)
- [The effective hotkey](docs/system_hotkey/effective_hotkey/README.md)
- [The conflicts of the keys](docs/system_hotkey/conflict/README.md)
- [The template](docs/template/README.md)
- [The catalog of the templates](docs/template/catalog/README.md)
- [The templates](docs/template/collection/README.md)
- [The preview of a template](docs/template/preview/README.md)
- [The gallery of the templates](docs/template/gallery/README.md)
- [The text of the default template](docs/template/default_text/README.md)
- [The destination of the text](docs/template/default_text/destination/README.md)
- [The generator of the template](docs/template/generator/README.md)
- [The composition of the generator](docs/template/generator/composition/README.md)
- [The error of the generator](docs/template/generator/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
