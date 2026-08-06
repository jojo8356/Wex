# Component Rendering Cases

The first Wex vertical slice is component rendering. It must prove that Wex keeps the useful parts of JavaScript/TypeScript frontend work while removing common rendering failures.

## Case 1: Missing Data During Render

JavaScript/TypeScript problem:

```tsx
function UserCard({ user }: { user?: User }) {
  return <h2>{user.name}</h2>
}
```

Failure: `user` can be `undefined`, but JSX still looks valid. TypeScript may catch this only when strictness and props are correct; runtime data can still violate the shape.

Strength to keep:

- Easy component props.
- Direct value interpolation in markup.

Wex correction:

```wex
client component UserCard(user: Option<User>) {
  view {
    match user {
      Some(u) => h2 { u.name }
      None => p(class: emptyState) {
        text("Utilisateur introuvable")
      }
    }
  }
}
```

Required behavior: absence must be explicit. A direct `user.name` access on `Option<User>` is a compile error.

## Case 2: Wrong Attribute Type

JavaScript/TypeScript problem:

```tsx
<button disabled="false">Save</button>
```

Failure: string `"false"` is truthy in HTML semantics, so the button may be disabled unexpectedly.

Strength to keep:

- HTML-like attributes.
- Simple boolean props.

Wex correction:

```wex
button(
  type: "button",
  disabled: form.pending
) {
  text("Save")
}
```

Required behavior: boolean HTML attributes accept `Bool`, not arbitrary strings. `disabled: "false"` is a compile error.

## Case 3: Conditional Rendering Becomes Ambiguous

JavaScript/TypeScript problem:

```tsx
{items.length && <List items={items} />}
```

Failure: when `items.length` is `0`, React can render `0` depending on expression placement.

Strength to keep:

- Compact conditional rendering.
- Expressions inside views.

Wex correction:

```wex
if items.isEmpty() {
  p(class: emptyState) { text("Aucun resultat") }
} else {
  List(items: items)
}
```

Required behavior: `view` conditionals must return view nodes, not arbitrary truthy/falsy values.

## Case 4: Unstable List Keys

JavaScript/TypeScript problem:

```tsx
todos.map((todo, index) => (
  <TodoItem key={index} todo={todo} />
))
```

Failure: index keys break identity when items are inserted, deleted, or reordered.

Strength to keep:

- Mapping collections to DOM.
- Efficient list updates.

Wex correction:

```wex
for todo in todos key todo.id {
  TodoItem(todo: todo)
}
```

Required behavior: dynamic lists require stable keys unless the compiler can prove the list is static.

## Case 5: Event Handler Executes During Render

JavaScript/TypeScript problem:

```tsx
<button onClick={cart.add(product.id)}>Add</button>
```

Failure: `cart.add` may run during render if it returns `void`, not a handler function.

Strength to keep:

- Passing event behavior near the element.
- Simple event syntax.

Wex correction:

```wex
button(
  onClick: event => cart.add(product.id)
) {
  text("Ajouter")
}
```

Required behavior: event attributes require an event handler type. Passing a non-handler expression is a compile error.

## Case 6: Class Name String Drift

JavaScript/TypeScript problem:

```tsx
<div className={`card ${isActive ? "acitve" : ""}`} />
```

Failure: typos in class strings are invisible unless extra tooling catches them.

Strength to keep:

- Dynamic classes.
- Tailwind-style utility strings when wanted.

Wex correction with scoped class identifiers:

```wex
div(class: [card, active when isActive]) {
  text(title)
}
```

Wex correction with Tailwind compatibility:

```wex
div(class: tw([
  "rounded-lg border p-4",
  "border-blue-600" when isActive
])) {
  text(title)
}
```

Required behavior: scoped class identifiers are checked against `style scoped`; Tailwind strings are checked when Tailwind metadata is available.

## Case 7: Accessibility Missing by Accident

JavaScript/TypeScript problem:

```tsx
<button onClick={closeModal}>
  <XIcon />
</button>
```

Failure: icon-only button has no accessible name.

Strength to keep:

- Icon-only UI.
- Composition.

Wex correction:

```wex
button(
  aria-label: "Fermer",
  onClick: event => closeModal()
) {
  Icon(name: "x")
}
```

Required behavior: interactive elements without text content or accessible name are compile-time accessibility errors.

## Case 8: Unsafe HTML Injection

JavaScript/TypeScript problem:

```tsx
<div dangerouslySetInnerHTML={{ __html: cmsHtml }} />
```

Failure: unsafe HTML is easy to pass through as a rendering detail.

Strength to keep:

- Controlled CMS/marketing HTML when required.

Wex correction:

```wex
unsafe html TrustedMarketingSnippet = sanitize(rawCmsHtml)

div {
  TrustedMarketingSnippet
}
```

Required behavior: raw HTML requires an explicit unsafe declaration and a trusted/sanitized type.

## Case 9: Rendering Pulls Server-Only Data

JavaScript/TypeScript problem:

```tsx
function UserMenu() {
  const token = process.env.SECRET_TOKEN
  return <span>{token}</span>
}
```

Failure: framework/build configuration decides whether this leaks, fails, or gets replaced.

Strength to keep:

- Components can receive server-loaded data.

Wex correction:

```wex
server function getSession(): Result<Session, AuthError>
  uses secret

client component UserMenu(session: Session) {
  view {
    span { session.user.name }
  }
}
```

Required behavior: `secret` and `database` effects are unavailable from `client component`.

## Case 10: Too Much Client Runtime for Static Markup

JavaScript/TypeScript problem:

```tsx
export function ProductTitle({ product }: Props) {
  return <h1>{product.name}</h1>
}
```

Failure: simple markup can still travel through a framework runtime, hydration path, or client bundle.

Strength to keep:

- Component composition.
- Server/static rendering.

Wex correction:

```wex
component ProductTitle(product: Product) {
  view {
    h1 { product.name }
  }
}
```

Required behavior: non-interactive components compile to static HTML/CSS with no hydration and no JavaScript dependency.

## Slice Acceptance Demo

The first component-rendering demo should include:

- typed props;
- `Option` or `Result` rendering;
- keyed list rendering;
- typed event handler;
- scoped CSS;
- Tailwind-compatible class block;
- accessible icon button;
- unsafe HTML rejection;
- client/server boundary rejection;
- static component with `hydration: none`;
- compiler report showing core `js_dependency: []`.
