# The generator of the template

`TemplateGenerator` is the application service that generates the default template. The command
`TemplateGeneration` reads the game from its source, composes the `DefaultText` and writes it to the
destination. Where the game cannot be read, nothing is written.
