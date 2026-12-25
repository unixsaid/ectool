# Ectool Manual

This manual covers the concepts, the recipe format, the context, selectors, and the available actions.
More information on how to use the CLI is available through its help command.

### Table of Contents

- [Concepts](#concepts)
- [Recipe](#recipe)
- [Context](#context)
- [Selectors](#selectors)
- [Available Actions](#available-actions)

### Concepts

- **Preset**: a combination of a base and its recipe.
- **Base**: the `.ecproj` file being patched. The file itself is never modified by the program.
- **Recipe**: a TOML file that declares parameters and actions.

### Recipe

A recipe has two parts: `[parameters]` and `[[actions]]`.

```toml
[parameters.caption]
type = "text"

[parameters.account]
type = "text"

[[actions]]
do = "set_field"
selector = 'base.items["1"].kind.layers[0].props.children[0].children[0].value.v.text'
value = { selector = "inputs.caption" }

[[actions]]
do = "set_field"
selector = 'base.items["1"].kind.layers[1].props.children[0].children[0].value.v.text'
value = { selector = "inputs.account" }
```

#### Parameters

Parameters are the requirements that a recipe needs in order to be applied properly. The program will error if a parameter is not supplied in some way. More information about supplying parameters when applying a preset using the CLI is available through the help option.

`[parameters.<name>]` declares one parameter, which will be available in the context and can be accessed through the selector `inputs.<name>`. The available parameter types are:

- **`text`**: a plain string.

#### Actions

An action is an operation that can be executed by the program. Actions are defined using `[[actions]]`. Each action has a `do` key that specifies which action to execute, along with the fields that action takes. See [Available Actions](#available-actions).

#### Values

Wherever an action takes a `value`, it can be a literal or a selector reference:

```toml
value = 5 # integer
value = 0.5 # float
value = true # boolean
value = "hello" # text
value = { selector = "inputs.caption" } # copied from the context
```

Some actions accept only a limited set of value types.

### Context

The context is the JSON document that selectors read from and write to. It has two roots:

- **`inputs`**: the values of the recipe's parameters, by name. A parameter declared as `[parameters.caption]` is available in the context as `inputs.caption`.
- **`base`**: the contents of the base project. It changes as the actions are executed, and its final content is the result returned by the program.

```json
{
  "inputs": {
    "caption": "hello",
    "account": "@foo"
  },
  "base": {
    ...
  }
}
```

### Selectors

A selector is essentially a path for accessing the context. The syntax follows JavaScript property access:

- The first segment must be a root: `inputs` or `base`.
- `.name` selects an object key.
- `[0]` selects an array index.
- `["key"]` selects an object key that is not a valid name, such as one that starts with a digit or contains spaces.

Examples:

- `inputs.caption`: the `caption` input
- `base.items["1"].kind.layers[0].props.children[0].children[0].value.v.text`: field `text` of the first layer of item `"1"`

### Available Actions

#### `set_field`

Overwrites an existing field in the base context with a value.

- `selector`: `Selector`
- `value`: `Value`

```toml
[[actions]]
do = "set_field"
selector = 'base.items["1"].kind.layers[0].props.children[0].children[0].value.v.text'
value = { selector = "inputs.caption" }
```

Fails if the target selector does not resolve or if a `value` selector does not resolve.
