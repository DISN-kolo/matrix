# matrix
42's Matrix exercise.

### Run everything

```
for f in examples/*.rs; do name=$(basename "$f" .rs); echo "=== $name ==="; cargo run -q --example "$name" || break; done
```
