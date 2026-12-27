# The template

`TemplateArguments` generate the default template from the catalog the program contains. Without `--output` the
file is the asset of `keybind_infrastructure_template_catalog_memory`, relative to the current directory, so
the program is started in the root of the repository. The same catalog yields the same bytes.

The catalog is part of the program, so after an extraction the program has to be compiled anew, which
`cargo run` does. The template is never edited by hand. It is committed together with the catalog it comes
from.
