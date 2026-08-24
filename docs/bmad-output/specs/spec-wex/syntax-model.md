# Syntax Model

## Function, Error, and Effect Example

```wex
function loadUser(id: UserId): Result<User, NetworkError>
  uses network {
  return http.get("/api/users/{id}").json<User>()
}
```

## Client and Server Example

```wex
server function getUser(id: UserId): Result<User, DbError>
  uses database, secret

client component UserCard(user: User) {
  view {
    h2 { user.name }
  }
}
```

## Option and Match Example

```wex
let user: Option<User> = findUser(id)

match user {
  Some(u) => render(u.name)
  None => render("Utilisateur introuvable")
}
```

## Page and State Example

Use `page` for the primary route-level view. A source file can contain at most one `page`.
State, future actions, and future event blocks belong inside the owning page or component body.
New code must not declare state or actions at top level.

Large pages should use explicit companion files named after the page. The main page stays the route entry and imports the supporting files it needs:

```text
Counter.wex
Counter.types.wex
Counter.fixtures.wex
Counter.tokens.wex
Counter.events.wex
Counter.components.wex
Counter.styles.wex
```

```wex
import "./Counter.types.wex"
import "./Counter.fixtures.wex"
import "./Counter.tokens.wex"
import "./Counter.events.wex"
```

`<Page>.types.wex` owns page data models, `<Page>.fixtures.wex` owns seed data, `<Page>.tokens.wex` owns design tokens, `<Page>.events.wex` owns reusable event declarations, `<Page>.components.wex` owns page-local reusable components, and `<Page>.styles.wex` owns extracted `style scoped` modules imported by the page.

Design tokens use explicit page ownership and semicolon-terminated CSS values:

```wex
tokens Counter {
  space.1: 4px;
  space.2: 8px;
}
```

`token(space.1)` in scoped or inline styles must resolve to a declared token and emits `var(--wex-space-1)` plus a `:root` custom property.

```wex
page Counter {
  state count: Int = 0

  Event[] events {
    btn.clicker: count += 1
  }

  view {
    h1 { text("Click counter") }

    button(id: "clicker", onClick: event => count += 1) {
      text("Count: {count}")
    }
  }
}
```

Reusable UI pieces remain `client component`; they are not the main page entry.

## HTML Requirements

Wex view syntax must support real web structure through typed element calls:

- element names;
- typed attributes;
- `data-*` attributes;
- ARIA attributes;
- events;
- refs;
- slots;
- children;
- fragments;
- unsafe HTML escape hatches.

Example:

```wex
client component ProfileCard(user: User) {
  view {
    article(
      id: "user-{user.id}",
      class: card,
      data-user-id: user.id,
      aria-label: "Profil de {user.name}"
    ) {
      img(src: user.avatarUrl, alt: "Photo de {user.name}")
      h2 { user.name }
      p(class: bio) { user.bio }
      slot actions
    }
  }
}
```

## CSS Requirements

Wex must support:

- `style scoped`;
- `style global audited`;
- inline style blocks;
- design tokens;
- pseudo-classes;
- media queries;
- keyframes;
- conditional classes;
- Tailwind-compatible utilities.

Example scoped CSS:

```wex
style scoped {
  .card {
    display: grid;
    gap: 12px;
    padding: token(space.4);
    border: 1px solid token(color.border);
  }

  .card:hover {
    border-color: token(color.accent);
  }

  @media (width < 640px) {
    .card {
      padding: token(space.3);
    }
  }
}
```

Example inline style:

```wex
div(
  class: productFooter,
  style: {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: space-between;
  }
) {
  span { product.price.format("EUR") }
}
```

`style: { ... }` is the canonical MVP inline style syntax. `style(...)` is deferred post-MVP.

## Tailwind Compatibility

Tailwind support must work inside the HTML-facing syntax and remain optional.

```wex
article(class: tw("rounded-lg border bg-white p-4 shadow-sm")) {
  h2(class: tw("text-xl font-bold text-gray-950")) {
    product.name
  }
}
```

Conditional Tailwind classes:

```wex
button(
  class: tw([
    "h-10 rounded-md px-4 font-bold",
    "bg-blue-600 text-white" when form.valid,
    "bg-gray-300 text-gray-600" when !form.valid
  ]),
  disabled: !form.valid
) {
  text("Envoyer")
}
```

## Conditional View

Wex `view` replaces JSX conditional patterns with compiler-visible control flow.

Required constructs:

- `if` / `else`;
- `match`;
- conditional classes;
- compatibility with scoped CSS and Tailwind.

Post-ProductCard first extension:

- `for`;
- keyed dynamic list items.

```wex
client component UserPanel(user: Option<User>) {
  view {
    section(class: panel) {
      if user is Some(u) {
        h2 { u.name }
        p(class: muted) { u.email }
      } else {
        p(class: emptyState) {
          text("Aucun utilisateur selectionne")
        }
      }
    }
  }
}
```

```wex
client component TodoList(todos: List<Todo>) {
  view {
    ul(class: todoList) {
      for todo in todos {
        li(
          key: todo.id,
          class: [todoItem, done when todo.done]
        ) {
          input(
            type: "checkbox",
            checked: todo.done,
            onChange: event => todo.toggle()
          )
          span { todo.title }
        }
      }
    }
  }
}
```
