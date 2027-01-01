### Serialization: 
  - Use syn to allow writing rust doc comments to
    before or after serialized output.

### Deserialization:
  - figure a better way to account for `deserialize_ignored_any` and 
    `deserialize_option` when having to parse seq/tuples instead of 
    being bash specific with checking for `(`.


### General
  - Learn GIT