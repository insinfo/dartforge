Production: `List.generate` with a closure written in the call is a loop there (JS274)

Every `List.generate` was one loop of the library, which calls a different closure for
each caller and makes all the lists at one place. V8 chooses how to keep the elements
by place, so a list of `double` made in a program with lists of lists boxed each
number, and was slow to read for as long as it lived. The allocation and the loop are
now in the function that asks for the list, as in dart2js, where the list is the first
thing that a statement evaluates. In the middle of an expression the call stays (JS352).

Case: corpus/js/1246. Test: crates/emit_js_production/tests/generated_lists.rs.

Closes #351
