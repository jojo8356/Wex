use std::{fmt, io};

use crate::syntax::SourceSpan;

/// Stable schema identifier for machine-readable Wex diagnostics.
pub const DIAGNOSTIC_SCHEMA_VERSION: &str = "wex.diagnostic.v1";

#[derive(Debug, Clone, PartialEq, Eq)]
/// Diagnostic severity emitted by the compiler.
pub enum Severity {
    /// Compilation cannot continue with valid output.
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Stable diagnostic code used by humans, tests, and external tooling.
pub enum DiagnosticCode {
    /// No input file was passed to the CLI.
    MissingInput,
    /// More CLI positional arguments were passed than the MVP accepts.
    TooManyArguments,
    /// The requested source file could not be read.
    FileNotFound,
    /// The lexer found a character outside the Wex grammar.
    UnknownToken,
    /// The lexer reached EOF before a string was closed.
    UnterminatedString,
    /// The parser expected a concrete token and found something else.
    ExpectedToken,
    /// A type field declaration omitted its `:` separator.
    ExpectedTypeFieldColon,
    /// A client component body has no required `view` block.
    MissingViewBlock,
    /// A view block contains a token that cannot start a view node.
    UnexpectedViewNode,
    /// A block was not closed before EOF.
    MissingBlockClose,
    /// A `match` branch pattern is outside the supported MVP shape.
    InvalidMatchPattern,
    /// The source used the reserved post-MVP `style(...)` call form.
    StyleCallPostMvp,
    /// A style declaration or rule failed the CSS grammar subset.
    InvalidStyleSyntax,
    /// A Tailwind helper call failed the Wex `tw(...)` grammar.
    InvalidTailwindSyntax,
    /// A referenced component property is not in scope.
    UnknownProp,
    /// A field access references a field absent from the resolved type.
    UnknownField,
    /// A type name is not declared and is not a builtin.
    UnknownType,
    /// Optional data was accessed without explicit pattern matching.
    OptionMustBeMatched,
    /// A condition expression did not resolve to `Bool`.
    ExpectedBoolCondition,
    /// A `for` expression was given a non-array value.
    ExpectedIterable,
    /// A dynamic list omitted a stable reconciliation key.
    MissingStableKey,
    /// An HTML attribute received a value with the wrong Wex type.
    AttributeTypeMismatch,
    /// An event handler was not expressed as a lambda.
    HandlerMustBeLambda,
    /// Client component code tried to perform a forbidden runtime effect.
    RuntimeEffectNotAllowed,
    /// Raw HTML was emitted without a trusted/sanitized type.
    UnsafeHtml,
    /// A URL-bearing attribute may evaluate to an unsafe URL.
    DangerousUrl,
    /// Inline CSS contains an unsafe value.
    UnsafeCss,
    /// A DOM reference would escape the compiler-managed lifetime.
    DomRefEscapesLifetime,
    /// An image element omitted explicit alternate text.
    MissingImgAlt,
    /// An interactive control has no accessible name.
    MissingInteractiveName,
    /// A scalar type check is unsupported or has invalid arguments.
    InvalidTypeCheck,
    /// A fixture value has the wrong type for its schema path.
    FixtureTypeMismatch,
    /// A fixture object contains a field absent from the Wex type.
    FixtureUnknownField,
    /// A fixture object is missing a required Wex field.
    FixtureMissingField,
    /// A fixture scalar failed a declared compile-time check.
    FixtureCheckFailed,
}

// Maps diagnostic enum variants to stable public code strings.
impl DiagnosticCode {
    /// Returns the canonical diagnostic code string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::MissingInput => "WEX0000_MISSING_INPUT",
            Self::TooManyArguments => "WEX0002_TOO_MANY_ARGUMENTS",
            Self::FileNotFound => "WEX0001_FILE_NOT_FOUND",
            Self::UnknownToken => "WEX0101_UNKNOWN_TOKEN",
            Self::UnterminatedString => "WEX0102_UNTERMINATED_STRING",
            Self::ExpectedToken => "WEX0201_EXPECTED_TOKEN",
            Self::ExpectedTypeFieldColon => "WEX0202_EXPECTED_TYPE_FIELD_COLON",
            Self::MissingViewBlock => "WEX0203_MISSING_VIEW_BLOCK",
            Self::UnexpectedViewNode => "WEX0204_UNEXPECTED_VIEW_NODE",
            Self::MissingBlockClose => "WEX0205_MISSING_BLOCK_CLOSE",
            Self::InvalidMatchPattern => "WEX0206_INVALID_MATCH_PATTERN",
            Self::StyleCallPostMvp => "WEX0207_STYLE_CALL_POST_MVP",
            Self::InvalidStyleSyntax => "WEX0208_INVALID_STYLE_SYNTAX",
            Self::InvalidTailwindSyntax => "WEX0209_INVALID_TAILWIND_SYNTAX",
            Self::UnknownProp => "WEX0301_UNKNOWN_PROP",
            Self::UnknownField => "WEX0302_UNKNOWN_FIELD",
            Self::UnknownType => "WEX0303_UNKNOWN_TYPE",
            Self::OptionMustBeMatched => "WEX0304_OPTION_MUST_BE_MATCHED",
            Self::ExpectedBoolCondition => "WEX0305_EXPECTED_BOOL_CONDITION",
            Self::ExpectedIterable => "WEX0309_EXPECTED_ITERABLE",
            Self::MissingStableKey => "WEX0310_MISSING_STABLE_KEY",
            Self::AttributeTypeMismatch => "WEX0306_ATTRIBUTE_TYPE_MISMATCH",
            Self::HandlerMustBeLambda => "WEX0307_HANDLER_MUST_BE_LAMBDA",
            Self::RuntimeEffectNotAllowed => "WEX0308_RUNTIME_EFFECT_NOT_ALLOWED",
            Self::UnsafeHtml => "WEX0401_UNSAFE_HTML",
            Self::DangerousUrl => "WEX0402_DANGEROUS_URL",
            Self::UnsafeCss => "WEX0403_UNSAFE_CSS",
            Self::DomRefEscapesLifetime => "WEX0404_DOM_REF_ESCAPES_LIFETIME",
            Self::MissingImgAlt => "WEX0501_MISSING_IMG_ALT",
            Self::MissingInteractiveName => "WEX0502_MISSING_INTERACTIVE_NAME",
            Self::InvalidTypeCheck => "WEX0601_INVALID_TYPE_CHECK",
            Self::FixtureTypeMismatch => "WEX0602_FIXTURE_TYPE_MISMATCH",
            Self::FixtureUnknownField => "WEX0603_FIXTURE_UNKNOWN_FIELD",
            Self::FixtureMissingField => "WEX0604_FIXTURE_MISSING_FIELD",
            Self::FixtureCheckFailed => "WEX0605_FIXTURE_CHECK_FAILED",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Structured compiler diagnostic with user guidance and machine-readable metadata.
pub struct Diagnostic {
    /// Stable diagnostic identifier.
    pub code: DiagnosticCode,
    /// Severity level for the diagnostic.
    pub severity: Severity,
    /// Short human-readable error message.
    pub message: Box<str>,
    /// Source span associated with the diagnostic when available.
    pub span: Option<SourceSpan>,
    /// Compiler or language contract that was violated.
    pub contract: Box<str>,
    /// Explanation of why the contract failed.
    pub cause: Box<str>,
    /// Actionable guidance for fixing the source.
    pub hint: Box<str>,
}

// Diagnostic factory and serialization methods.
impl Diagnostic {
    /// Builds the diagnostic emitted when no input file is supplied.
    pub fn missing_input() -> Self {
        Self::new(
            DiagnosticCode::MissingInput,
            None,
            "Aucun fichier .wex fourni.",
            "CLI input",
            "wexc a ete lance sans chemin de fichier source.",
            "Utilise: wexc <path-to-file.wex>",
        )
    }

    /// Builds the diagnostic emitted when the CLI receives too many positional arguments.
    pub fn too_many_arguments() -> Self {
        Self::new(
            DiagnosticCode::TooManyArguments,
            None,
            "Trop d'arguments fournis.",
            "CLI input",
            "Story 1.1 accepte exactement un chemin de fichier source.",
            "Utilise: wexc <path-to-file.wex>",
        )
    }

    /// Builds the diagnostic emitted when the source path cannot be loaded.
    pub fn file_not_found(path: String, err: io::Error) -> Self {
        Self::new(
            DiagnosticCode::FileNotFound,
            None,
            format!("Impossible de lire le fichier source `{path}`."),
            "Source loading",
            format!("{err}"),
            "Verifie que le chemin existe et pointe vers un fichier .wex lisible.",
        )
    }

    /// Builds the diagnostic emitted for an unsupported lexer character.
    pub fn unknown_token(span: SourceSpan, ch: char) -> Self {
        Self::new(
            DiagnosticCode::UnknownToken,
            Some(span),
            format!("Token inconnu `{ch}`."),
            "Lexical grammar",
            "Le caractere ne fait pas partie du lexique Wex MVP.",
            "Supprime le caractere ou remplace-le par une syntaxe Wex valide.",
        )
    }

    /// Builds the diagnostic emitted for an unterminated string literal.
    pub fn unterminated_string(span: SourceSpan) -> Self {
        Self::new(
            DiagnosticCode::UnterminatedString,
            Some(span),
            "String literal non termine.",
            "Lexical grammar",
            "Le lexer a atteint la fin du fichier avant un guillemet fermant.",
            "Ajoute un guillemet fermant a la string.",
        )
    }

    /// Builds the diagnostic emitted when the parser requires a specific token.
    pub fn expected_token(span: SourceSpan, expected: &str, contract: &str) -> Self {
        Self::new(
            DiagnosticCode::ExpectedToken,
            Some(span),
            format!("Token attendu: {expected}."),
            contract,
            "Le parser a rencontre une syntaxe qui ne correspond pas a la grammaire Wex MVP.",
            format!("Ajoute {expected} ou corrige la structure autour de cet emplacement."),
        )
    }

    /// Builds the diagnostic emitted when a type field misses its colon.
    pub fn expected_type_field_colon(span: SourceSpan, field_name: &str) -> Self {
        Self::new(
            DiagnosticCode::ExpectedTypeFieldColon,
            Some(span),
            "Champ de type invalide: syntaxe attendue `field: Type`.",
            "Type declaration field grammar",
            format!("Le champ `{field_name}` n'est pas suivi par `:`."),
            format!(
                "Ecris `{field_name}: ProductId` ou `{field_name}: <Type>` selon le type attendu."
            ),
        )
    }

    /// Builds the diagnostic emitted when a client component lacks `view`.
    pub fn missing_view_block(span: SourceSpan) -> Self {
        Self::new(
            DiagnosticCode::MissingViewBlock,
            Some(span),
            "Bloc `view` obligatoire manquant dans le `client component`.",
            "client component body",
            "Le body du composant client s'est termine sans bloc `view`.",
            "Ajoute `view { ... }` dans le body du composant.",
        )
    }

    /// Builds the diagnostic emitted for an invalid view node start.
    pub fn unexpected_view_node(span: SourceSpan) -> Self {
        Self::new(
            DiagnosticCode::UnexpectedViewNode,
            Some(span),
            "Noeud `view` inattendu.",
            "View grammar",
            "Le token courant ne peut pas commencer un element, `text`, `fragment`, `if` ou `match`.",
            "Remplace ce contenu par un nœud `view` valide.",
        )
    }

    /// Builds the diagnostic emitted when a block closing brace is missing.
    pub fn missing_block_close(span: SourceSpan) -> Self {
        Self::new(
            DiagnosticCode::MissingBlockClose,
            Some(span),
            "Accolade fermante `}` manquante.",
            "Block grammar",
            "Le parser a atteint la fin du fichier avant de fermer le bloc courant.",
            "Ajoute `}` pour fermer le bloc.",
        )
    }

    /// Builds the diagnostic emitted for unsupported MVP match patterns.
    pub fn invalid_match_pattern(span: SourceSpan) -> Self {
        Self::new(
            DiagnosticCode::InvalidMatchPattern,
            Some(span),
            "Pattern `match` invalide.",
            "Match grammar",
            "Le MVP accepte seulement `Some(name)` et `None` dans ce bloc `match`.",
            "Utilise `Some(description) { ... }` ou `None { ... }`.",
        )
    }

    /// Builds the diagnostic emitted for the reserved `style(...)` syntax.
    pub fn style_call_post_mvp(span: SourceSpan) -> Self {
        Self::new(
            DiagnosticCode::StyleCallPostMvp,
            Some(span),
            "`style(...)` est une syntaxe post-MVP.",
            "Inline style grammar",
            "Le MVP accepte uniquement `style: { ... }` pour les styles inline.",
            "Remplace par `style: { property: value; }`.",
        )
    }

    /// Builds the diagnostic emitted for invalid Wex style syntax.
    pub fn invalid_style_syntax(span: SourceSpan) -> Self {
        Self::new(
            DiagnosticCode::InvalidStyleSyntax,
            Some(span),
            "Syntaxe style invalide.",
            "Style grammar",
            "Le parser attend une règle CSS scoped ou une déclaration `property: value;`.",
            "Corrige la règle style ou ferme le bloc courant.",
        )
    }

    /// Builds the diagnostic emitted for invalid Tailwind helper syntax.
    pub fn invalid_tailwind_syntax(span: SourceSpan) -> Self {
        Self::new(
            DiagnosticCode::InvalidTailwindSyntax,
            Some(span),
            "Syntaxe Tailwind `tw(...)` invalide.",
            "Tailwind grammar",
            "Le parser attend `tw([ \"classes\" ... ])` avec `when condition` optionnel.",
            "Utilise `class: tw([ \"grid gap-3\" \"opacity-50\" when condition ])`.",
        )
    }

    /// Builds the diagnostic emitted when a prop name is not in scope.
    pub fn unknown_prop(span: SourceSpan, prop_name: &str) -> Self {
        Self::new(
            DiagnosticCode::UnknownProp,
            Some(span),
            format!("Prop inconnue `{prop_name}`."),
            "Component scope",
            "L'identifiant n'existe pas dans les paramètres du composant ou dans les bindings locaux connus.",
            format!("Declare `{prop_name}` comme paramètre du composant ou corrige le nom."),
        )
    }

    /// Builds the diagnostic emitted when a field is absent from a resolved type.
    pub fn unknown_field(span: SourceSpan, type_name: &str, field_name: &str) -> Self {
        Self::new(
            DiagnosticCode::UnknownField,
            Some(span),
            format!("Champ inconnu `{field_name}`."),
            "Field access",
            format!("Le type `{type_name}` ne déclare pas le champ `{field_name}`."),
            "Utilise un champ déclaré sur ce type ou corrige le type de la prop.",
        )
    }

    /// Builds the diagnostic emitted when a type name cannot be resolved.
    pub fn unknown_type(span: SourceSpan, type_name: &str) -> Self {
        Self::new(
            DiagnosticCode::UnknownType,
            Some(span),
            format!("Type inconnu `{type_name}`."),
            "Type resolution",
            "Le type du paramètre n'est ni un type déclaré ni un builtin MVP autorisé.",
            format!("Ajoute `type {type_name} = {{ ... }}` ou utilise un type connu."),
        )
    }

    /// Builds the diagnostic emitted when optional data is accessed directly.
    pub fn option_must_be_matched(span: SourceSpan, type_name: &str) -> Self {
        Self::new(
            DiagnosticCode::OptionMustBeMatched,
            Some(span),
            format!("Un `{type_name}` doit être ouvert explicitement avant accès champ."),
            "Option access",
            "Le rendu tente d'accéder à une valeur optionnelle comme si elle était toujours présente.",
            "Utilise `match value { Some(x) { ... } None { ... } }` avant d'utiliser la valeur interne.",
        )
    }

    /// Builds the diagnostic emitted when a condition is not boolean.
    pub fn expected_bool_condition(span: SourceSpan, actual_type: &str) -> Self {
        Self::new(
            DiagnosticCode::ExpectedBoolCondition,
            Some(span),
            format!("Condition invalide: `Bool` attendu, `{actual_type}` reçu."),
            "Checked condition",
            "Les conditions `if` et `when` doivent produire un booléen.",
            "Compare explicitement la valeur, par exemple `product.stock == 0`.",
        )
    }

    /// Builds the diagnostic emitted when an HTML attribute receives the wrong type.
    pub fn attribute_type_mismatch(
        span: SourceSpan,
        attribute: &str,
        expected_type: &str,
        actual_type: &str,
    ) -> Self {
        Self::new(
            DiagnosticCode::AttributeTypeMismatch,
            Some(span),
            format!(
                "Attribut `{attribute}` invalide: `{expected_type}` attendu, `{actual_type}` reçu."
            ),
            "HTML attribute typing",
            "La valeur de l'attribut ne correspond pas au type HTML attendu.",
            format!("Fournis une expression `{expected_type}` pour `{attribute}`."),
        )
    }

    /// Builds the diagnostic emitted when `for` receives a non-array expression.
    pub fn expected_iterable(span: SourceSpan, actual_type: &str) -> Self {
        Self::new(
            DiagnosticCode::ExpectedIterable,
            Some(span),
            "`for` attend une valeur iterable de type `Array<T>`.",
            "For expression type",
            format!("L'expression fournie a le type `{actual_type}`."),
            "Passe une prop `Array<T>` ou transforme la valeur avant le `for`.",
        )
    }

    /// Builds the diagnostic emitted when a dynamic list omits a stable key.
    pub fn missing_stable_key(span: SourceSpan, binding: &str) -> Self {
        Self::new(
            DiagnosticCode::MissingStableKey,
            Some(span),
            "`for` dynamique sans clé stable.",
            "Stable list identity",
            "Les listes dynamiques doivent déclarer une identité pour éviter les erreurs de réconciliation DOM.",
            format!("Ajoute `key {binding}.id` ou une autre clé stable après l'iterable du `for`."),
        )
    }

    /// Builds the diagnostic emitted when an event handler is not a lambda.
    pub fn handler_must_be_lambda(span: SourceSpan, event_name: &str) -> Self {
        Self::new(
            DiagnosticCode::HandlerMustBeLambda,
            Some(span),
            format!("Handler `{event_name}` invalide: une lambda est obligatoire."),
            "Event handler typing",
            "L'expression exécute probablement une action pendant le render.",
            format!("Utilise `{event_name}: event => action(...)`."),
        )
    }

    /// Builds the diagnostic emitted when client code asks for a forbidden effect.
    pub fn runtime_effect_not_allowed(span: SourceSpan, effect: &str) -> Self {
        Self::new(
            DiagnosticCode::RuntimeEffectNotAllowed,
            Some(span),
            format!("Effet runtime `{effect}` interdit dans `client component`."),
            "Client runtime effect boundary",
            "L'effet demandé dépasse la frontière runtime autorisée du composant client MVP.",
            "Déplace cet effet hors du composant client ou expose une action autorisée.",
        )
    }

    /// Builds the diagnostic emitted when raw HTML lacks a trusted type.
    pub fn unsafe_html(span: SourceSpan, actual_type: &str) -> Self {
        Self::new(
            DiagnosticCode::UnsafeHtml,
            Some(span),
            format!("HTML brut unsafe: `TrustedHtml` attendu, `{actual_type}` reçu."),
            "unsafe_html",
            "Une insertion HTML brute ne peut pas être émise sans type trusted/sanitized.",
            "Utilise une valeur `TrustedHtml` issue d'un sanitizer explicite.",
        )
    }

    /// Builds the diagnostic emitted when a URL attribute may be unsafe.
    pub fn dangerous_url(span: SourceSpan, attr_name: &str) -> Self {
        Self::new(
            DiagnosticCode::DangerousUrl,
            Some(span),
            format!("URL dangereuse dans `{attr_name}`."),
            "url_checks",
            "La valeur peut produire une URL `javascript:`.",
            "Utilise une URL relative sûre, HTTPS, ou un type URL validé.",
        )
    }

    /// Builds the diagnostic emitted when inline CSS contains unsafe content.
    pub fn unsafe_css(span: SourceSpan, value: &str) -> Self {
        Self::new(
            DiagnosticCode::UnsafeCss,
            Some(span),
            format!("Valeur CSS inline unsafe `{value}`."),
            "unsafe_css",
            "Le style inline contient une valeur CSS pouvant injecter ou charger du contenu unsafe.",
            "Utilise des tokens CSS sûrs ou une valeur statique sans `url(...)`/`javascript:`.",
        )
    }

    /// Builds the diagnostic emitted when a DOM reference escapes its lifetime.
    pub fn dom_ref_escapes_lifetime(span: SourceSpan, attr_name: &str) -> Self {
        Self::new(
            DiagnosticCode::DomRefEscapesLifetime,
            Some(span),
            format!("Ref DOM directe interdite via `{attr_name}`."),
            "DOM handle lifetime",
            "Le core Wex ne permet pas d'exposer un noeud DOM comme valeur persistante ou prop libre.",
            "Utilise uniquement les handles DOM opaques générés par le compilateur et libérés avec l'instance du composant.",
        )
    }

    /// Builds the diagnostic emitted when an image lacks alternate text.
    pub fn missing_img_alt(span: SourceSpan) -> Self {
        Self::new(
            DiagnosticCode::MissingImgAlt,
            Some(span),
            "Image sans attribut `alt`.",
            "img_alt",
            "Un élément `img` doit fournir une alternative textuelle explicite dans le MVP.",
            "Ajoute `alt: \"description\"` ou un texte alternatif typé pour cette image.",
        )
    }

    /// Builds the diagnostic emitted when an interactive element lacks a name.
    pub fn missing_interactive_name(span: SourceSpan, tag_name: &str) -> Self {
        Self::new(
            DiagnosticCode::MissingInteractiveName,
            Some(span),
            format!("Contrôle interactif `{tag_name}` sans nom accessible."),
            "interactive_names",
            "Le contrôle n'a ni texte lisible ni attribut `aria-label`.",
            format!("Ajoute du texte visible ou `{tag_name}(aria-label: \"action\")`."),
        )
    }

    /// Builds the diagnostic emitted when a scalar check is invalid.
    pub fn invalid_type_check(
        span: SourceSpan,
        check_name: &str,
        target_type: &str,
        expected: &str,
    ) -> Self {
        Self::new(
            DiagnosticCode::InvalidTypeCheck,
            Some(span),
            format!("Check de type `{check_name}` invalide pour `{target_type}`."),
            "Strict type schema checks",
            format!("Le check `{check_name}` ne peut pas être appliqué au type `{target_type}`."),
            format!("Utilise ce check sur {expected} ou remplace-le par un check compatible."),
        )
    }

    /// Builds the diagnostic emitted when fixture data has the wrong type.
    pub fn fixture_type_mismatch(
        span: SourceSpan,
        path: &str,
        expected_type: &str,
        actual_type: &str,
    ) -> Self {
        Self::new(
            DiagnosticCode::FixtureTypeMismatch,
            Some(span),
            format!("Fixture `{path}` invalide: `{expected_type}` attendu, `{actual_type}` reçu."),
            "Strict fixture schema validation",
            "La fixture ne respecte pas le schema de type Wex déclaré.",
            "Corrige la valeur de fixture ou ajuste le type déclaré explicitement.",
        )
    }

    /// Builds the diagnostic emitted when fixture data contains an unknown field.
    pub fn fixture_unknown_field(span: SourceSpan, path: &str, type_name: &str) -> Self {
        Self::new(
            DiagnosticCode::FixtureUnknownField,
            Some(span),
            format!("Champ de fixture inconnu `{path}`."),
            "Strict object schema shape",
            format!("Le type `{type_name}` ne déclare pas ce champ et les objets Wex sont stricts par défaut."),
            "Supprime ce champ ou ajoute-le au type Wex déclaré.",
        )
    }

    /// Builds the diagnostic emitted when fixture data omits a required field.
    pub fn fixture_missing_field(span: SourceSpan, path: &str, type_name: &str) -> Self {
        Self::new(
            DiagnosticCode::FixtureMissingField,
            Some(span),
            format!("Champ de fixture obligatoire manquant `{path}`."),
            "Strict object schema shape",
            format!("Le type `{type_name}` exige ce champ."),
            "Ajoute ce champ à la fixture ou déclare-le en `Option<T>` si son absence est valide.",
        )
    }

    /// Builds the diagnostic emitted when a fixture value fails a scalar check.
    pub fn fixture_check_failed(span: SourceSpan, path: &str, check_name: &str) -> Self {
        Self::new(
            DiagnosticCode::FixtureCheckFailed,
            Some(span),
            format!("Fixture `{path}` ne respecte pas le check `{check_name}`."),
            "Strict scalar schema check",
            "La valeur compile-time échoue contre une contrainte attachée au type Wex.",
            "Corrige la valeur ou ajuste explicitement le check du type.",
        )
    }

    // Creates a structured diagnostic from shared fields.
    fn new(
        code: DiagnosticCode,
        span: Option<SourceSpan>,
        message: impl Into<String>,
        contract: impl Into<String>,
        cause: impl Into<String>,
        hint: impl Into<String>,
    ) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into().into_boxed_str(),
            span,
            contract: contract.into().into_boxed_str(),
            cause: cause.into().into_boxed_str(),
            hint: hint.into().into_boxed_str(),
        }
    }

    /// Serializes the diagnostic in the current CLI output format.
    pub fn to_cli_string(&self) -> String {
        self.to_json_string()
    }

    /// Serializes the diagnostic as compact JSON without external serde dependency.
    pub fn to_json_string(&self) -> String {
        let span = self
            .span
            .map(|span| format!(r#"{{"start":{},"end":{}}}"#, span.start, span.end))
            .unwrap_or_else(|| "null".to_string());
        format!(
            "{{\"schema_version\":\"{}\",\"code\":\"{}\",\"severity\":\"{}\",\"message\":\"{}\",\"span\":{},\"contract\":\"{}\",\"cause\":\"{}\",\"hint\":\"{}\"}}",
            DIAGNOSTIC_SCHEMA_VERSION,
            self.code.as_str(),
            self.severity,
            escape_json(&self.message),
            span,
            escape_json(&self.contract),
            escape_json(&self.cause),
            escape_json(&self.hint),
        )
    }
}

// Converts severity values to their wire-format string.
impl fmt::Display for Severity {
    // Writes the lowercase severity used in diagnostic JSON.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Error => f.write_str("error"),
        }
    }
}

// Escapes the JSON string characters used by diagnostic messages.
fn escape_json(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}
