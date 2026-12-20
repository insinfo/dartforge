import 'package:ngx_next/core.dart';

@Directive(selector: '[tag]')
class Tag {}

@Component(selector: 'tag-list', template: '<ng-content />')
class TagList {
  @ContentChildren(Tag)
  QueryList<Tag>? tags;

  @ContentChildren(Tag, descendants: true, emitDistinctChangesOnly: false)
  late QueryList<Tag> all;

  @ContentChild('first', static: true)
  ElementRef<Object>? first;

  @ContentChild(TemplateRef)
  late TemplateRef<Object> body;

  final signalTags = contentChildren(Tag);
  final signalTag = contentChild.required<Tag>(Tag, read: ElementRef);
}

@Component(
  selector: 'queries-probe',
  imports: [Tag, TagList],
  template: '''
<p #top>1</p>
<tag-list #list>
  <b tag #first>2</b>
  <div><i tag>3</i></div>
  @if (on) { <u tag #late>4</u> }
  <ng-template><s>5</s></ng-template>
</tag-list>
<ng-container #anchor></ng-container>
<ng-template #tpl>6</ng-template>
@for (x of xs; track x) { <em #item tag>{{ x }}</em> }
''',
)
class QueriesProbe {
  bool on = true;
  List<int> xs = [];

  @ViewChild('top')
  ElementRef<Object>? first;

  @ViewChild('late')
  late ElementRef late;

  @ViewChild('anchor', read: ViewContainerRef, static: true)
  ViewContainerRef? anchor;

  @ViewChildren('item, late')
  QueryList<ElementRef>? items;

  @ViewChild(TagList)
  TagList? list;

  final tpl = viewChild.required<TemplateRef<Object>>('tpl');
  final tags = viewChildren(Tag);
  final lists = viewChild<ElementRef>('list', read: ElementRef);
}
