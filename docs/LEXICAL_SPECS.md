---
{
  "@context": "https://nxdlang.org/schema",
  "doc_id": "RO002",
  "title": "RO002 Lexical Specification",
  "description": "Lexer syntax rules ",
  "layer": "Root",
  "category": "Lexical",
  "keywords": ["lexer", "syntax", "rules", "identifiers", "keywords", "operators", "literals"],
  "doc_version": "1.0",
  "status": "active"
}
---


# RO002 LEXICAL SPECIFICATIONS

Below is the complete, structured NXD identifier specification 

## NXD Identifier Rules (Capitalized)

1. Identifier Character Set

**Identifiers may contain:**

• A–Z (uppercase letters only)
• 0–9 (digits)
• _ (underscore)


This gives you predictable, easy‑to‑tokenize identifiers.

**Examples:**

X
MY_VAR
PERSON_AGE
MAP2D


2. Identifiers MUST begin with a letter

Identifiers cannot begin with digits or underscores.

Valid:

X1
DATA_3
MAP2D


Invalid:

1X
_AGE
__TEMP


This prevents ambiguity with numeric literals and operators.


3. Identifiers are ALWAYS capitalized

This is your signature rule.

**Identifiers must be:**

• fully capitalized
• no lowercase letters allowed
• no mixed case


Valid:

USER
TOTAL_SUM
FACTORIAL


Invalid:

user
Total_Sum
Factorial


This gives NXD a unique visual identity and makes parsing trivial.


4. Identifier Categories

**Identifiers fall into these categories:**

• Variable identifiers
• Function identifiers
• Type identifiers
• Module identifiers
• Constant identifiers
• Trait identifiers
• Generic identifiers


All follow the same capitalization rule.


5. Identifier Naming Conventions

**To keep NXD readable and consistent:**

• Use _ to separate words
• Avoid long identifiers
• Prefer descriptive names
• Use ALL_CAPS for everything


Examples:

TOTAL_COUNT
USER_NAME
PROCESS_DATA


This is similar to SQL’s uppercase style but applied to a programming language.


6. Mutability Rules

NXD uses keyword‑based mutability, not identifier‑based mutability.

• LET → mutable
• CONST → immutable


Identifiers themselves do not encode mutability.

Example:

LET X SET 10
CONST MAX_VALUE SET 100


7. Scope Rules

Identifiers follow lexical scoping:

• inner scopes shadow outer scopes
• module identifiers define namespaces
• type identifiers define type scopes
• function identifiers define local scopes


Example:

FUNC TEST():
    LET X SET 10
    LOOP:
        LET X SET 20   # shadows outer X


8. Reserved Identifiers

Identifiers that match keywords are not allowed.

Invalid:

LET LET SET 10
FUNC RETURN SET 5


This prevents ambiguity.


Visual Example of NXD Identifier Rules

MODULE MATH

FUNC FACTORIAL(N):
    IF N EQ 0:
        RETURN 1
    ELSE:
        RETURN N MUL FACTORIAL(N SUB 1)


Identifiers: MODULE, MATH, FUNC, FACTORIAL, N, RETURN
All capitalized.
Literals (0, 1) remain lowercase.


Why these identifier rules are perfect for NXD

• Easy for agents to parse
• Easy for compilers to tokenize
• Zero ambiguity with literals
• Strong visual identity
• Consistent across Nim, Elixir, and D mappings
• Perfect for documentation generation
• Perfect for AST and IR design

---

## NXD Keyword List (Capitalized)


Core Declarations

• LET — variable binding
• CONST — immutable binding
• FUNC — function definition
• TYPE — type definition
• MODULE — module definition
• IMPORT — import external modules
• EXPORT — expose module items
• ALIAS — type or module alias


Control Flow

• IF
• ELSE
• MATCH — pattern matching
• CASE — match branch
• LOOP — general loop
• BREAK
• CONTINUE
• RETURN


Pattern Matching

• MATCH
• CASE
• WHEN — conditional pattern
• OTHERWISE — default case


Type System

• TYPE
• ENUM
• STRUCT
• UNION
• GENERIC
• TRAIT — interface/behavior
• IMPL — trait implementation
• AS — type cast
• IS — type check



Concurrency

• SPAWN — create a process/task
• AWAIT — async wait
• ASYNC — async block
• SEND — message passing
• RECV — receive message
• SYNC — synchronization primitive


Error Handling

• TRY
• CATCH
• THROW
• RAISE
• FINALLY


Memory & Resource Rules

• NEW — allocate
• FREE — deallocate
• MOVE — ownership transfer
• CLONE — deep copy
• BORROW — temporary reference


Compilation & Meta

• MACRO — compile‑time macro
• INLINE — inline hint
• COMPILE — compile‑time block
• EXTERN — foreign function interface
• TARGET — specify Nim/Elixir/D output


These are essential for a transpiling language.


• ALL operators are CAPITALIZED
• ALL literals and everything else remain lowercase
• Operators are grouped by purpose


This gives NXD a clean, readable, AI‑friendly, and compiler‑friendly foundation.


NXD Operator List (Capitalized)

Arithmetic Operators

• ADD — addition
• SUB — subtraction
• MUL — multiplication
• DIV — division
• MOD — modulo
- NEG - numeric negation
.

Assignment Operators

• SET — basic assignment
• SETADD — +=
• SETSUB — -=
• SETMUL — *=
• SETDIV — /=


Capitalizing assignment operators gives NXD a unique visual identity.


Comparison Operators

• EQ — equal
• NEQ — not equal
• GT — greater than
• LT — less than
• GTE — greater or equal
• LTE — less or equal


Logical Operators

• AND
• OR
• NOT


These are readable, capitalized, and easy for agents to parse.


Pattern Operators

• MATCHES — pattern match
• IN — membership
• HAS — structural presence
• PIPECASE — pattern pipeline


Pipeline Operators

• PIPE — forward pipeline
• PIPEMAP — pipeline map
• PIPEFILTER — pipeline filter


Concurrency Operators

• SEND — send message
• RECV — receive message
• AWAIT — wait for async result
• SPAWN — spawn process/task


Memory & Ownership Operators

• NEW — allocate
• FREE — deallocate
• MOVE — transfer ownership
• CLONE — deep copy
• BORROW — temporary reference


Type Operators

• AS — type cast
• IS — type check
• OF — type membership
• GEN — generic instantiation


Meta & Compile-Time Operators

• MACRO — compile‑time macro
• INLINE — inline hint
• COMPILE — compile‑time block
• EXTERN — foreign function interface
• TARGET — specify Nim/Elixir/D output


These are essential for a transpiling language.


Visual Example of NXD Operators in Action

FUNC PROCESS_DATA(X):
    LET CLEANED SET PIPEMAP(X, TRIM)
    LET FILTERED SET PIPEFILTER(CLEANED, IS_VALID)
    RETURN FILTERED


Capitalized operators make the flow extremely readable.


Why this operator list works

• Capitalization rule is preserved
• Easy for agents to parse and generate
• Clear mapping into Nim, Elixir, and D
• Supports functional, procedural, and systems paradigms
• Gives NXD a unique visual identity
• Compiler‑friendly and IR‑friendly
• Perfect for multi‑agent reasoning


This operator list is strong enough to support NXD as a standalone language and as a transpiler.

---

## NXD Literal Rules

NXD uses lowercase spellings for Boolean, none, and primitive type literals. Numeric literals use their defined notation, including case-insensitive hexadecimal digits introduced by the uppercase HEX marker.

### Numeric Literals

NXD supports numeric literals representing integer and floating-point values.

Numeric notation is distinct from the resulting numeric type.

Supported numeric representations:

Decimal integers
Floating-point literals
Hexadecimal integers introduced by HEX

**Decimal integer examples:**

0
1
42
1000

**Floating-point examples:**

3.14
2.5
0.001

**Hexadecimal integer examples:**

HEX FF
HEX face
HEX DeAdBeEf
HEX 8D3A28
HEX 0

**Hexadecimal rules:**

HEX is uppercase.
Whitespace is required between HEX and its value.
Valid hexadecimal digits are 0-9, A-F, and a-f.
Uppercase, lowercase, and mixed-case hexadecimal digits are permitted.
The # prefix is not used.
Hexadecimal values are represented using NXD's existing int type.
Values must fit within the supported signed 64-bit integer range.
Hexadecimal values may represent colors, bitmasks, or other numeric data, but HEX does not define a color type.
General numeric rules:

Numeric literals do not contain underscores.
Negative values use the unary NEG operator.
Binary subtraction uses SUB.
Numeric literals do not use implicit type suffixes.

**Examples:**

LET VALUE SET 42
LET NEGATIVE_VALUE SET NEG 5
LET DIFFERENCE SET 10 SUB NEG 5
LET COLOR_VALUE SET HEX FF5733
 
 ---

### String Literals

Strings are lowercase unless they contain user data.

Valid examples

"hello world"
"nxdlanguage"
"example"


Rules

• Strings are enclosed in double quotes
• Escape sequences allowed: \n, \t, \", \\
• Unicode allowed
• Case inside strings is not enforced (strings represent raw data)


Boolean Literals

Boolean values are lowercase:

true
false


NXD uses:

none

Instead of null, nil, or None.


Collection Literals

Collections are lowercase and use punctuation, not keywords.

Lists

[1, 2, 3]
["a", "b", "c"]


Maps

{ "a": 1, "b": 2 }


Rules

• Collections are lowercase
• Keys inside maps may be lowercase or strings
• Identifiers inside collections remain capitalized


Example:

[USER_ID, 10, "name"]


Function Literal / Lambda

NXD supports lowercase lambda literals:

fn(x) => x mul 2


Rules:

• fn is lowercase
• parameters follow identifier rules (capitalized)
• body uses capitalized operators


Example:

LET DOUBLE SET fn(X) => X MUL 2


Type Literal

NXD uses lowercase type literals for primitive types:

int
float
string
bool
none


But user-defined types follow identifier rules:

TYPE PERSON { NAME: string, AGE: int }


This creates a clean separation between:

• primitive types (lowercase)
• user types (capitalized)


🧠 Visual Example of NXD Literal Rules
MODULE MATH

FUNC FACTORIAL(N):
    IF N EQ 0:
        RETURN 1
    ELSE:
        RETURN N MUL FACTORIAL(N SUB 1)


Literals: 0, 1
Identifiers: MODULE, MATH, FUNC, FACTORIAL, N
Operators: EQ, MUL, SUB
Keywords: IF, RETURN, ELSE

Everything is visually distinct.


Why these literal rules are perfect for NXD

• Clear visual separation between literals and capitalized constructs
• Easy for agents to parse and generate
• Easy for compilers to tokenize
• Consistent across Nim, Elixir, and D mappings
• Supports functional, procedural, and systems paradigms
• Perfect for documentation and teaching agents
• Future‑proof for IR and transpiler design


This completes the lexical foundation of NXD.

