# The generator of the template

`TemplateGenerator` is the application service that generates the default template. The command
`TemplateGeneration` reads the catalog from its source, composes the `DefaultText` and writes it to the
destination. Where the catalog cannot be read, nothing is written.
