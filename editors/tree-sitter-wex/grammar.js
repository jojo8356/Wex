/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

module.exports = grammar({
  name: 'wex',

  extras: $ => [
    /\s/,
    $.comment,
  ],

  conflicts: $ => [
    [$._view_statement, $.call_expression],
    [$.view_element, $.call_expression],
    [$.expression, $.view_element],
    [$.type_reference, $._expression_primary],
  ],

  rules: {
    source_file: $ => repeat($._top_level_declaration),

    _top_level_declaration: $ => choice(
      $.import_statement,
      $.type_declaration,
      $.seo_declaration,
      $.tokens_declaration,
      $.page_declaration,
      $.component_declaration,
      $.fixture_declaration,
      $.actions_declaration,
      $.style_block
    ),

    // --- Imports ---
    import_statement: $ => choice(
      seq('import', 'icons', 'from', field('provider', $.string)),
      seq('import', field('source', $.string))
    ),

    // --- Type Declarations ---
    type_declaration: $ => seq(
      'type',
      field('name', $.type_identifier),
      '=',
      field('definition', choice($.type_record, $.type_reference, $.type_annotated))
    ),

    type_record: $ => seq(
      '{',
      repeat($.type_field),
      '}'
    ),

    type_field: $ => seq(
      field('name', $.identifier),
      ':',
      field('type', $.type_reference)
    ),

    type_annotated: $ => seq(
      $.type_reference,
      $.annotation
    ),

    annotation: $ => seq(
      field('name', $.annotation_identifier),
      optional(seq('(', commaSep($._expression_primary), ')'))
    ),

    type_reference: $ => seq(
      field('name', $.type_identifier),
      optional(seq('<', commaSep1($.type_reference), '>'))
    ),

    // --- SEO Declarations ---
    seo_declaration: $ => seq(
      'seo',
      field('name', $.identifier),
      '{',
      repeat($.seo_property),
      '}'
    ),

    seo_property: $ => seq(
      field('key', $.identifier),
      ':',
      field('value', $.string)
    ),

    // --- Tokens Declarations ---
    tokens_declaration: $ => seq(
      'tokens',
      field('name', $.identifier),
      '{',
      repeat($.token_property),
      '}'
    ),

    token_property: $ => seq(
      field('key', $.token_key),
      ':',
      field('value', choice($.number, $.color, $.string, $.identifier, $.css_value)),
      optional(';')
    ),

    token_key: $ => /[a-zA-Z_][a-zA-Z0-9_]*(\.[a-zA-Z0-9_-]+)+/,

    // --- Page & Component Declarations ---
    page_declaration: $ => seq(
      'page',
      field('name', $.type_identifier),
      '{',
      repeat($._page_item),
      '}'
    ),

    _page_item: $ => choice(
      $.state_declaration,
      $.view_block,
      $.style_block,
      $.actions_declaration,
      $.events_declaration
    ),

    component_declaration: $ => seq(
      optional(field('modifier', choice('client', 'server'))),
      'component',
      field('name', $.type_identifier),
      optional($.parameter_list),
      '{',
      repeat($._component_item),
      '}'
    ),

    parameter_list: $ => seq(
      '(',
      commaSep($.parameter),
      ')'
    ),

    parameter: $ => seq(
      field('name', $.identifier),
      ':',
      field('type', $.type_reference)
    ),

    _component_item: $ => choice(
      $.state_declaration,
      $.view_block,
      $.style_block,
      $.actions_declaration,
      $.events_declaration
    ),

    state_declaration: $ => seq(
      'state',
      field('name', $.identifier),
      ':',
      field('type', $.type_reference),
      '=',
      field('value', $.expression)
    ),

    // --- Actions & Events ---
    actions_declaration: $ => seq(
      'actions',
      field('name', $.type_identifier),
      '{',
      repeat($.action_method),
      '}'
    ),

    action_method: $ => seq(
      field('name', $.identifier),
      '(',
      commaSep($.parameter),
      ')',
      optional(seq(':', field('return_type', $.type_reference))),
      optional(seq('uses', 'state')),
      field('body', $.block)
    ),

    events_declaration: $ => seq(
      'Event[]',
      'events',
      '{',
      repeat($.event_entry),
      '}'
    ),

    event_entry: $ => seq(
      field('event_target', $.token_key),
      ':',
      field('handler', $.expression)
    ),

    // --- Fixture Declarations ---
    fixture_declaration: $ => seq(
      'fixture',
      field('target', $.identifier),
      field('name', $.identifier),
      choice(
        $.fixture_repeat,
        $.fixture_table,
        seq('=', $.expression),
        $.object_literal
      )
    ),

    fixture_repeat: $ => seq(
      'repeat',
      field('count', $.number),
      field('body', $.object_literal)
    ),

    fixture_table: $ => seq(
      'table',
      '{',
      repeat($.fixture_table_row),
      '}'
    ),

    fixture_table_row: $ => seq(
      repeat1(choice($.identifier, $.string, $.number, $.boolean, 'None', seq('Some(', $.expression, ')'))),
      ';'
    ),

    // --- View & Elements ---
    view_block: $ => seq(
      'view',
      '{',
      repeat($._view_statement),
      '}'
    ),

    _view_statement: $ => choice(
      $.view_element,
      $.arrow_element,
      $.if_statement,
      $.match_statement,
      $.for_statement
    ),

    view_element: $ => prec(2, seq(
      field('tag', $.identifier),
      optional($.attribute_list),
      optional(field('body', $.view_children_block))
    )),

    arrow_element: $ => prec(3, seq(
      field('tag', $.identifier),
      optional($.attribute_list),
      '->',
      field('child', choice($.view_element, $.expression))
    )),

    view_children_block: $ => seq(
      '{',
      repeat($._view_statement),
      '}'
    ),

    attribute_list: $ => seq(
      '(',
      commaSep($.attribute),
      ')'
    ),

    attribute: $ => seq(
      field('key', choice($.identifier, $.attribute_name)),
      ':',
      field('value', choice($.expression, $.inline_style_block))
    ),

    attribute_name: $ => /[a-zA-Z_][a-zA-Z0-9_-]*/,

    inline_style_block: $ => seq(
      '{',
      repeat($.css_declaration),
      '}'
    ),

    // --- Control Flow ---
    if_statement: $ => prec.right(seq(
      'if',
      field('condition', $.expression),
      field('consequence', $.view_children_block),
      optional(seq(
        'else',
        field('alternative', choice($.if_statement, $.view_children_block))
      ))
    )),

    match_statement: $ => seq(
      'match',
      field('value', $.expression),
      '{',
      repeat($.match_arm),
      '}'
    ),

    match_arm: $ => seq(
      field('pattern', choice(
        seq('Some', '(', field('binding', $.identifier), ')'),
        'None',
        $.identifier
      )),
      field('body', $.view_children_block)
    ),

    for_statement: $ => seq(
      'for',
      field('item', $.identifier),
      'in',
      field('iterable', $.expression),
      'key',
      field('key', $.expression),
      field('body', $.view_children_block)
    ),

    // --- Styles (CSS) ---
    style_block: $ => seq(
      'style',
      optional(field('modifier', 'scoped')),
      '{',
      repeat($.css_rule),
      '}'
    ),

    css_rule: $ => choice(
      $.css_media_query,
      seq(
        field('selector', $.css_selector),
        '{',
        repeat($.css_declaration),
        '}'
      )
    ),

    css_media_query: $ => seq(
      '@media',
      field('query', /[^\{]+/),
      '{',
      repeat($.css_rule),
      '}'
    ),

    css_selector: $ => /[a-zA-Z0-9_\-\.\:\s\>\+\~]+/,

    css_declaration: $ => seq(
      field('property', $.identifier),
      ':',
      field('value', choice($.css_value, $.token_call, $.number, $.color, $.identifier, $.string)),
      optional(';')
    ),

    css_value: $ => /[^;\}]+/,

    token_call: $ => seq(
      'token',
      '(',
      field('token', choice($.token_key, $.identifier)),
      ')'
    ),

    tw_call: $ => seq(
      'tw',
      '(',
      choice(
        $.string,
        $.array_literal
      ),
      ')'
    ),

    // --- Expressions ---
    expression: $ => choice(
      $._expression_primary,
      $.binary_expression,
      $.assignment_expression,
      $.arrow_function,
      $.when_expression
    ),

    _expression_primary: $ => choice(
      $.identifier,
      $.type_identifier,
      $.string,
      $.number,
      $.boolean,
      $.null,
      $.color,
      $.member_expression,
      $.call_expression,
      $.token_call,
      $.tw_call,
      $.array_literal,
      $.object_literal,
      $.parenthesized_expression
    ),

    parenthesized_expression: $ => seq('(', $.expression, ')'),

    arrow_function: $ => seq(
      field('parameter', choice($.identifier, seq('(', commaSep($.identifier), ')'))),
      '=>',
      field('body', choice($.expression, $.block))
    ),

    when_expression: $ => prec.left(1, seq(
      field('value', $.expression),
      'when',
      field('condition', $.expression)
    )),

    assignment_expression: $ => prec.right(1, seq(
      field('left', choice($.identifier, $.member_expression)),
      field('operator', choice('=', '+=', '-=', '*=', '/=')),
      field('right', $.expression)
    )),

    binary_expression: $ => {
      const table = [
        [choice('||'), 1],
        [choice('&&'), 2],
        [choice('==', '!=', '<', '<=', '>', '>='), 3],
        [choice('+', '-'), 4],
        [choice('*', '/'), 5],
      ];

      return choice(...table.map(([operator, precedence]) =>
        prec.left(precedence, seq(
          field('left', $.expression),
          field('operator', operator),
          field('right', $.expression)
        ))
      ));
    },

    member_expression: $ => prec(8, seq(
      field('object', $._expression_primary),
      '.',
      field('property', $.identifier)
    )),

    call_expression: $ => prec(7, seq(
      field('function', choice($.identifier, $.member_expression)),
      '(',
      commaSep(choice($.expression, $.attribute)),
      ')'
    )),

    array_literal: $ => seq(
      '[',
      repeat(choice($.expression, $.string)),
      ']'
    ),

    object_literal: $ => seq(
      '{',
      repeat($.object_field),
      '}'
    ),

    object_field: $ => seq(
      field('key', $.identifier),
      optional(seq(':', field('value', $.expression)))
    ),

    block: $ => seq(
      '{',
      repeat(choice($._top_level_declaration, $._view_statement, $.expression, seq('return', optional($.expression)))),
      '}'
    ),

    // --- Terminals ---
    identifier: $ => /[a-z_][a-zA-Z0-9_]*/,
    type_identifier: $ => /[A-Z][a-zA-Z0-9_]*/,
    annotation_identifier: $ => /@[a-zA-Z_][a-zA-Z0-9_]*/,

    string: $ => seq(
      '"',
      repeat(choice(
        /[^"\\{]+/,
        $.escape_sequence,
        $.interpolation
      )),
      '"'
    ),

    escape_sequence: $ => /\\[nrt"'\\]/,
    interpolation: $ => /\{[a-zA-Z0-9_]+\}/,

    number: $ => /\d+(\.\d+)?(px|rem|em|%|vh|vw|ms|s|deg|fr)?/,
    color: $ => /#[0-9a-fA-F]{3,8}/,
    boolean: $ => choice('true', 'false'),
    null: $ => 'null',

    comment: $ => token(choice(
      seq('//', /.*/),
      seq('/*', /[^*]*\*+([^/*][^*]*\*+)*/, '/')
    )),
  }
});

function commaSep(rule) {
  return optional(commaSep1(rule));
}

function commaSep1(rule) {
  return seq(rule, repeat(seq(optional(','), rule)), optional(','));
}
