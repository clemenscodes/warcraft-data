# The type of a regeneration

`RegenerationType` states when a unit regenerates its hit points: at any time, at night, on blight
or never. `RegenerationType::from(text)` accepts the spelling of the game in any case, and a foreign
text regenerates at any time.
