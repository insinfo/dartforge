import '../../../core.dart';
import 'linker.dart';

@Directive(selector: '[ngIf]')
class NgIf {
  NgIf(TemplateRef template, ViewContainerRef container);

  @Input()
  set ngIf(Object? value) {}
}

@Directive(selector: '[ngFor][ngForOf]')
class NgFor {
  NgFor(TemplateRef template, ViewContainerRef container);

  @Input()
  Iterable<Object?>? ngForOf;
}

@Pipe('uppercase')
class UpperCasePipe implements PipeTransform {
  String? transform(String? value) => value;
}

@Pipe('join')
class JoinPipe implements PipeTransform {
  String transform(Object? value, [String separator = ',', int? limit]) => '';
}

const coreDirectives = [NgIf, NgFor];

const commonPipes = [UpperCasePipe, JoinPipe];
