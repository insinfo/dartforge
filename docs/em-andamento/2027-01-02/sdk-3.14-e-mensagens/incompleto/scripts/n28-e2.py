exec(open('e1.py').read().split("e=F('expressions.rs')")[0])
import os
if not os.path.exists(R+'mod.rs'): raise SystemExit('mod')
d=F('declarations.rs')
# enum
d.put('''        let mut members = if self.at_op(Op::Semicolon) {
            let end = self.advance().span;
            self.require(Feature::EnhancedEnums, end);
''','''        let mut members = if self.at_op(Op::Semicolon) {
            let end = self.advance().span;
            // The CFE reports the members, and a `;` without any is nothing to it.
            if !(self.features.for_compilers() && self.at_op(Op::RBrace)) {
                self.require(Feature::EnhancedEnums, end);
            }
''')
d.put('''        // `endEnumConstant` (`AstBuilder`): at the arguments, when there are any.
        let arguments_at = self.span();
        let arguments = if self.at_op(Op::LParen) {
            Some(self.parse_arguments()?)
        } else {
            None
        };
        if arguments.is_some() {
            self.require(Feature::EnhancedEnums, arguments_at);
        } else if !type_args.is_empty() || constructor.is_some() {
            self.require(Feature::EnhancedEnums, after_name);
        }
''','''        let arguments_at = self.span();
        let with_type_or_name = !type_args.is_empty() || constructor.is_some();
        let arguments = if !self.at_op(Op::LParen) {
            if with_type_or_name {
                self.require(Feature::EnhancedEnums, after_name);
            }
            None
        } else if self.features.for_compilers() && !self.features.has(Feature::EnhancedEnums) {
            // `endEnumElement` of the CFE: without the feature it does not look at the
            // arguments, whatever they are, and only what comes before them is an error.
            if with_type_or_name {
                self.require(Feature::EnhancedEnums, after_name);
            }
            self.skip_arguments()?;
            None
        } else {
            // `endEnumConstant` (`AstBuilder`): at the arguments.
            let arguments = self.parse_arguments()?;
            self.require(Feature::EnhancedEnums, arguments_at);
            Some(arguments)
        };
''')
# params of declarations
d.put('''                self.parse_formal_parameters()?
            };
            let body_start = self.pos;''','''                self.parse_declared_parameters()?
            };
            let body_start = self.pos;''')
d.put('''                    self.params_owner = self.parameter_owner(mods, top_level);
                    self.parse_formal_parameters()?;
''','''                    self.params_owner = self.parameter_owner(mods, top_level);
                    self.parse_declared_parameters()?;
''')
d.put('''(name, Some(self.parse_formal_parameters()?))''','''(name, Some(self.parse_declared_parameters()?))''',2)
d.put('''            self.params_owner = self.parameter_owner(mods, false);
        }
        let parameters = self.parse_formal_parameters()?;''','''            self.params_owner = self.parameter_owner(mods, false);
        }
        let parameters = self.parse_declared_parameters()?;''')
d.put('''    /// Called as soon as the declaration turns out to be a method.
''','''    /// The formal parameters of a function, a method or a constructor of the program.
    fn parse_declared_parameters(&mut self) -> PResult<Vec<crate::ast::Parameter>> {
        let outer = std::mem::replace(&mut self.checks_new, true);
        let parameters = self.parse_formal_parameters();
        self.checks_new = outer;
        parameters
    }

    /// Called as soon as the declaration turns out to be a method.
''')
d.put('''        let saved = (self.in_async, self.in_generator);
        self.in_async = matches!(modifier, AsyncModifier::Async | AsyncModifier::AsyncStar);
''','''        let saved = (self.in_async, self.in_generator, self.checks_new);
        self.checks_new |= expect_semicolon && self.body_depth == 0 && self.at_op(Op::LBrace);
        self.in_async = matches!(modifier, AsyncModifier::Async | AsyncModifier::AsyncStar);
''')
d.put('''        (self.in_async, self.in_generator) = saved;
        Ok((modifier, body?))
''','''        (self.in_async, self.in_generator, self.checks_new) = saved;
        Ok((modifier, body?))
''')
d.save()
e=F('expressions.rs')
e.put('''        if self.at_kw(Keyword::New) {
            let token = self.advance();
            self.require(Feature::ConstructorTearoffs, token.span);
            return Ok(self.name_from("new", token.span));
''','''        if self.at_kw(Keyword::New) {
            let token = self.advance();
            // The CFE only sees the word while it reads the parameters or the block of a
            // declaration: elsewhere `C.new()` is the constructor in any version.
            if self.checks_new || !self.features.for_compilers() {
                self.require(Feature::ConstructorTearoffs, token.span);
            }
            return Ok(self.name_from("new", token.span));
''')
e.put('''                named_seen |= name.is_some();
                if named_seen
                    && name.is_none()
                    && !self.features.has(Feature::NamedArgumentsAnywhere)
                {''','''                named_seen |= name.is_some();
                if named_seen
                    && name.is_none()
                    && !self.features.has(Feature::NamedArgumentsAnywhere)
                    && !self.unread
                {''')
e.put('''    fn restore(&mut self, checkpoint: Checkpoint) {
        self.undo_splices(checkpoint.splices);
        self.pos = checkpoint.pos;
''','''    /// Reads the arguments of a constant of an enum that the compilers do not look at: only
    /// what their parser refuses is an error. None of its nodes stays in the tree.
    pub(crate) fn skip_arguments(&mut self) -> PResult<()> {
        let checkpoint = self.checkpoint();
        let outer = std::mem::replace(&mut self.unread, true);
        let arguments = self.parse_arguments();
        self.unread = outer;
        self.forget_nodes(&checkpoint);
        arguments.map(|_| ())
    }

    fn restore(&mut self, checkpoint: Checkpoint) {
        self.undo_splices(checkpoint.splices);
        self.pos = checkpoint.pos;
        self.forget_nodes(&checkpoint);
        self.diagnostics.truncate(checkpoint.diagnostics);
        self.depth = checkpoint.depth;
        self.expression_depth = checkpoint.expression_depth;
        self.statement_depth = checkpoint.statement_depth;
        self.too_deep.set(checkpoint.too_deep);
        self.in_async = checkpoint.in_async;
        self.in_generator = checkpoint.in_generator;
        self.in_type_args = checkpoint.in_type_args;
    }

    /// Takes out of the tree the nodes made since `checkpoint`.
    fn forget_nodes(&mut self, checkpoint: &Checkpoint) {
''')
e.put('''        self.ast.functions.truncate(checkpoint.functions);
        self.diagnostics.truncate(checkpoint.diagnostics);
        self.depth = checkpoint.depth;
        self.expression_depth = checkpoint.expression_depth;
        self.statement_depth = checkpoint.statement_depth;
        self.too_deep.set(checkpoint.too_deep);
        self.in_async = checkpoint.in_async;
        self.in_generator = checkpoint.in_generator;
        self.in_type_args = checkpoint.in_type_args;
    }
''','''        self.ast.functions.truncate(checkpoint.functions);
        (self.ast.local_metadata).retain(|(s, _)| (s.0 as usize) < checkpoint.stmts);
    }
''')
e.save()
m=F('mod.rs')
m.put('''    pub(crate) fn require(&mut self, f: Feature, span: Span) {
        if !self.features.has(f) {
''','''    ///
    /// In what the compilers do not look at ([`Self::unread`]), only the features that
    /// fasta's parser checks by itself.
    pub(crate) fn require(&mut self, f: Feature, span: Span) {
        let in_parser = matches!(
            f,
            Feature::Patterns | Feature::DotShorthands | Feature::TripleShift
        );
        if !self.features.has(f) && (in_parser || !self.unread) {
''')
m.put('''    /// The unit uses the syntax of a disabled feature that the 3.6.2 analyzer
''','''    /// The name `new` of a constructor in an expression is checked
    /// ([`Feature::ConstructorTearoffs`]) also when compiling: in the parameters and in the
    /// block body of a declaration.
    pub(crate) checks_new: bool,
    /// Reading what the compilers parse and do not look at ([`Parser::skip_arguments`]).
    pub(crate) unread: bool,
    /// The unit uses the syntax of a disabled feature that the 3.6.2 analyzer
''')
m.put('''            params_owner: modifiers::ParameterOwner::Other,
''','''            params_owner: modifiers::ParameterOwner::Other,
            checks_new: false,
            unread: false,
''')
m.save()
f=F('w/crates/frontend/src/features.rs')
f.put('''/// The features whose syntax or meaning depends on the version of the library,
/// before and after the 3.6 floor, and the experiments DartForge tracks go here. The names are those of `tools/experimental_features.yaml`.
''','''/// The features whose syntax or meaning depends on the version of the library,
/// before and after the 3.6 floor, and the experiments DartForge tracks go
/// here. The names are those of `tools/experimental_features.yaml`.
''')
f.put('''    /// The tool's current version, without experiments.
''','''    /// The same features for the compilers, which follow the CFE where it accepts
    /// what the analyzer refuses in an old library ([`Self::for_compilers`]).
    pub fn compiling(self) -> Self {
        LibraryFeatures {
            bits: self.bits | COMPILING,
            ..self
        }
    }

    /// These are the features of a unit that is read to be compiled, and not for
    /// the analyzer.
    #[inline]
    pub fn for_compilers(self) -> bool {
        self.bits & COMPILING != 0
    }

    /// The tool's current version, without experiments.
''')
f.put('''impl LibraryFeatures {
    /// The features of a library at version''','''/// The bit of [`LibraryFeatures::for_compilers`], above those of the features.
const COMPILING: u32 = 1 << 31;

impl LibraryFeatures {
    /// The features of a library at version''')
f.save()
l=F('w/crates/elements/src/load.rs')
l.put('''            let (default_version, marker) =
                own_version(source, uri, path, config, current_version, diagnostics);
            LibraryFeatures::for_library(
                marker.map(|m| m.0),
                default_version,
                current_version,
                experiments,
            )
''','''            let (default_version, marker) =
                own_version(source, uri, path, config, current_version, diagnostics);
            let features = LibraryFeatures::for_library(
                marker.map(|m| m.0),
                default_version,
                current_version,
                experiments,
            );
            if config.libraries_by_uri {
                features.compiling()
            } else {
                features
            }
''')
l.save()
