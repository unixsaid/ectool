## Ectool

Ectool is a patcher that applies the actions defined in a TOML recipe to an [EffectCraft](https://github.com/storytold/effectcraft) project file (.ecproj).

Run the binary with the `--help` option for program usage and checkout the [Manual](./Manual.md) for details on how to create recipes.

### Build Instructions

Build the CLI binary from source with:

```sh
$ cargo build --bin ectool --release
```

### Note

Ectool does not render projects with EffectCraft automatically, and it does not support bulk editing. It only does one thing which is to patch a project file with a recipe.
