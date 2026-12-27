# The identity

`RecordIdentity` compares, orders and hashes without regard to the case of ASCII, exactly as the
`ObjectIdentity` of the catalog does, so the objects have the same order in both. It owns its text,
because a parsed text is never `'static`.
