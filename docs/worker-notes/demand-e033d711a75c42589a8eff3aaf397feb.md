I will inspect the number-form index, C generator, and existing binding checks.
I will preserve existing signatures and fixtures and generate any missing C forms.
I will run focused Rust/C/generator/lint checks; the full gate belongs to the factory.

Initial coverage test added; it must fail before the C form generator exists. Scalar-only form exports will use the existing panic guard and detail writer.
