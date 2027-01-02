"""cells.py: writes w/<cell>/ (a package each) for the table of FE149; official.sh runs `dart analyze` of both SDKs over w/, ours.sh the published dartforge"""
import os
C={}
def o(name,text,**files): C[name]=dict({'analysis_options.yaml':text},**{k.replace('__','/').replace('_yaml','.yaml'):v for k,v in files.items()})
A='analyzer:\n'
for s in ('analyzer','linter','code-style','formatter','plugins','include'):
    k=s.replace('-','')
    o('top_%s_null'%k,s+':\n'); o('top_%s_text'%k,s+': none\n'); o('top_%s_list'%k,s+': [x]\n'); o('top_%s_number'%k,s+': 3\n')
    if s!='include': o('top_%s_map'%k,s+': {x: y}\n')
for s in ('errors','enable-experiment','exclude','language','optional-checks','cannot-ignore','plugins','strong-mode'):
    k=s.replace('-','')
    for n,v in (('null',''),('text',' none'),('list',' [x]'),('map',' {x: y}'),('listoflist',' [[x]]'),('listofnumber',' [1, true]')): o('an_%s_%s'%(k,n),A+'  '+s+':'+v+'\n')
for s,ks in (('language',('strict-casts','strict-inference','strict-raw-types')),('optional-checks',('chrome-os-manifest-checks','propagate-linter-exceptions')),('strong-mode',('declaration-casts','implicit-casts','implicit-dynamic'))):
    for k in ks:
        for n,v in (('true','true'),('upper','TRUE'),('text','yes'),('null',''),('list','[a]'),('quoted','"true"'),('number','1')): o('b_%s_%s'%(k.replace('-',''),n),A+'  '+s+':\n    '+k+': '+v+'\n')
for k in ('chrome-os-manifest-checks','propagate-linter-exceptions'): o('oc_scalar_'+k[:6].replace('-',''),A+'  optional-checks: '+k+'\n')
for n,v in (('true','true'),('upper','TRUE'),('ignore','ignore'),('Ignore','Ignore'),('text','yes'),('null',''),('list','[a]'),('map','{a: b}'),('info','info'),('include','include'),('number','1'),('quoted','"true"')): o('err_'+n.replace('I','U'),A+'  errors:\n    dead_code: '+v+'\n    unused_import: info\n')
o('err_number_key',A+'  errors:\n    1: ignore\n    true: ignore\n    ? [a]\n    : ignore\n')
o('err_null_last',A+'  errors:\n    dead_code:\n')
o('err_null_then',A+'  errors:\n    dead_code:\n    todo: ignore\nlinter:\n')
R='linter:\n  rules:\n'
for n,v in (('true','true'),('false','false'),('upper','TRUE'),('ignore','ignore'),('info','info'),('warning','warning'),('error','error'),('Error','Error'),('text','yes'),('null',''),('list','[a]'),('map','{a: b}'),('number','1'),('quoted','"true"')): o('rule_'+n.replace('Er','Ur'),R+'    avoid_print: '+v+'\n')
o('rule_group',R+'    style: {avoid_print: true}\n'); o('rule_unknown_false',R+'    no_such_rule: false\n'); o('rule_unknown_null',R+'    no_such_rule:\n'); o('rule_unknown_bad',R+'    no_such_rule: 1\n')
o('rules_null','linter:\n  rules:\n'); o('rules_text','linter:\n  rules: none\n'); o('rules_listoflist',R+'    - [avoid_print]\n    - {avoid_print: true}\n    - 1\n    - true\n    -\n')
o('rules_duplicate',R+'    - avoid_print\n    - avoid_print\n'); o('rules_duplicate_map',R+'    avoid_print: true\n    avoid_print: false\n')
o('rules_pair',R+'    - always_use_package_imports\n    - prefer_relative_imports\n'); o('rules_pair_map',R+'    always_use_package_imports: true\n    prefer_relative_imports: info\n'); o('rules_pair_off',R+'    always_use_package_imports: true\n    prefer_relative_imports: false\n')
o('rules_three',R+'    - always_specify_types\n    - avoid_types_on_closure_parameters\n    - omit_local_variable_types\n    - avoid_types_on_closure_parameters\n')
for r in ('package_api_docs','unsafe_html','avoid_null_checks_in_equality_operators','iterable_contains_unrelated_type','list_remove_unrelated_type','invariant_booleans','avoid_as','super_goes_last','prefer_equal_for_default_values','use_if_null_to_convert_nulls_to_bools','always_require_non_null_named_parameters','enable_null_safety','avoid_returning_null','prefer_final_parameters','avoid_final_parameters','unnecessary_ignore','require_trailing_commas','avoid_unstable_final_fields','unreachable_from_main','literal_only_boolean_expressions'): o('state_'+r,R+'    - '+r+'\n')
o('state_off',R+'    package_api_docs: false\n    avoid_as: false\n')
o('linter_keys','linter:\n  rules:\n    - avoid_print\n  plugins: x\n  1: x\n')
o('top_unknown','annalyzer: x\nanalyzer:\n  foo: x\n  1: x\n'); o('root_list','- a\n'); o('root_text','abc\n'); o('root_empty',''); o('root_comment','# nothing\n'); o('syntax','analyzer: [\n'); o('syntax_tab','analyzer:\n\terrors: x\n'); o('duplicate_key','analyzer:\n  errors: {}\n  errors: {}\n')
for n,v in (('true','true'),('text','yes'),('null',''),('list','[a]'),('number','1')): o('style_'+n,'code-style:\n  format: '+v+'\n')
o('style_key','code-style:\n  foo: x\n  1: x\n  [a]: x\n')
for n,v in (('ok','80'),('zero','0'),('minus','-1'),('text','wide'),('null',''),('list','[1]'),('quoted','"80"'),('hex','0x50'),('real','80.0')): o('width_'+n,'formatter:\n  page_width: '+v+'\n')
for n,v in (('ok','preserve'),('automate','automate'),('text','yes'),('null',''),('number','1'),('list','[preserve]')): o('commas_'+n,'formatter:\n  trailing_commas: '+v+'\n')
o('formatter_key','formatter:\n  foo: x\n  1: x\n')
o('cannot_names',A+'  cannot-ignore:\n    - error\n    - info\n    - Error\n    - dead_code\n    - DEAD_CODE\n    - avoid_print\n    - no_such\n    - 1\n    - [a]\n')
o('exclude_names',A+'  exclude:\n    - lib/**\n    - /abs/**\n    - 1\n    - [a]\n    -\n')
o('experiments',A+'  enable-experiment:\n    - macros\n    - no-such\n    - non-nullable\n    - no-non-nullable\n    - records\n    - no-macros\n    - enhanced-parts\n    - primary-constructors\n    - dot-shorthands\n    - macros\n')
o('legacy_two',A+'  plugins: [a, b, a, 1]\n'); o('legacy_map',A+'  plugins:\n    a: x\n    b: x\n'); o('legacy_one',A+'  plugins: a\n')
P='plugins:\n'
o('plugin_ok',P+'  a: ^1.0.0\n  b:\n    version: any\n    diagnostics:\n      x: true\n      y: info\n  c:\n    path: ../x\n  d:\n    git: https://x\n'); o('plugin_null',P+'  a:\n'); o('plugin_list',P+'  a: [x]\n'); o('plugin_number',P+'  a: 1\n  2: x\n'); o('plugin_keys',P+'  a:\n    foo: x\n    1: x\n    hosted: x\n')
o('plugin_diag',P+'  a:\n    version: any\n    diagnostics: x\n  b:\n    diagnostics:\n      x: yes\n      y: [1]\n      z: no\n  c:\n    diagnostics:\n      x:\n'); o('plugin_git',P+'  a:\n    git: 1\n  b:\n    git: [x]\n  c:\n    git:\n      url: 1\n      ref: [x]\n      foo: x\n      tag_pattern: x\n  d:\n    git:\n'); o('plugin_over',P+'  dependency_overrides: x\n'); o('plugin_over_map',P+'  dependency_overrides:\n    a: 1\n    b:\n      foo: x\n    c: ^1.0.0\n')
U='linter:\n  rules:\n    - no_such_rule\n'
o('inc_list','include: [a.yaml, b.yaml]\n',a_yaml='linter: {}\n',b_yaml='linter: {}\n'); o('inc_list_block','include:\n  - a.yaml\n  - no.yaml\n  - 1\n  - [a.yaml]\n  - a.yaml\n',a_yaml=U); o('inc_list_empty','include: []\n')
o('inc_one','include: a.yaml\n',a_yaml=U); o('inc_quoted','include: "a.yaml"\n',a_yaml=U); o('inc_quoted_missing','include: "no.yaml"\n'); o('inc_missing','include: no.yaml\n'); o('inc_dir','include: d\n',d__x_yaml=''); o('inc_package','include: package:nope/x.yaml\n'); o('inc_uri','include: http://x/y.yaml\n')
o('inc_nested_missing','include: a.yaml\n',a_yaml='include: no.yaml\n'); o('inc_nested_list','include: a.yaml\n',a_yaml='include: [b.yaml, no.yaml]\n',b_yaml=U)
o('inc_syntax','include: a.yaml\n',a_yaml='analyzer: [\n'); o('inc_nested_syntax','include: a.yaml\n',a_yaml='include: b.yaml\n',b_yaml='analyzer: [\n'); o('inc_notmap','include: a.yaml\n',a_yaml='- x\n'); o('inc_emptyfile','include: a.yaml\n',a_yaml='')
o('rec_self','include: analysis_options.yaml\n'); o('rec_sub','include: sub/b.yaml\n',sub__b_yaml='include: ../analysis_options.yaml\n'); o('rec_dot','include: ./analysis_options.yaml\n'); o('rec_other','include: a.yaml\n',a_yaml='include: b.yaml\n',b_yaml='include: a.yaml\n'); o('rec_other_sub','include: sub/a.yaml\n',sub__a_yaml='include: b.yaml\n',sub__b_yaml='include: ../sub/a.yaml\n'); o('rec_included_self','include: a.yaml\n',a_yaml='include: a.yaml\n'); o('inc_diamond','include: [a.yaml, b.yaml]\n',a_yaml='include: c.yaml\n',b_yaml='include: c.yaml\n',c_yaml=U)
PK='linter:\n  rules:\n    - always_use_package_imports\n'; RL='linter:\n  rules:\n    - prefer_relative_imports\n'
o('pair_included','include: a.yaml\n'+RL,a_yaml=PK); o('pair_siblings','include: [a.yaml, b.yaml]\n',a_yaml=PK,b_yaml=RL); o('pair_siblings_off','include: [a.yaml, b.yaml]\nlinter:\n  rules:\n    prefer_relative_imports: false\n',a_yaml=PK,b_yaml=RL); o('pair_in_included','include: a.yaml\n',a_yaml=PK+'    - prefer_relative_imports\n'); o('pair_nested','include: a.yaml\n',a_yaml='include: b.yaml\n'+RL,b_yaml=PK); o('pair_replaced','include: a.yaml\nlinter:\n  rules:\n    always_use_package_imports: false\n    prefer_relative_imports: true\n',a_yaml=PK)
o('dup_included','include: a.yaml\n'+PK,a_yaml=PK); o('state_included','include: a.yaml\n',a_yaml=R+'    - package_api_docs\n    - avoid_as\n')
o('legacy_included','include: a.yaml\n'+A+'  plugins: b\n',a_yaml=A+'  plugins: a\n'); o('legacy_included_two','include: a.yaml\n',a_yaml=A+'  plugins: [a, b]\n'); o('legacy_siblings','include: [a.yaml, b.yaml]\n',a_yaml=A+'  plugins: a\n',b_yaml=A+'  plugins: b\n')
o('errors_included','include: a.yaml\n',a_yaml=A+'  errors:\n    nope: ignore\n    dead_code: yes\n')
o('sub_folder','linter:\n  rules: []\n',lib__analysis_options_yaml=U,test__deep__analysis_options_yaml='include: no.yaml\n'); o('sub_only','',lib__src__analysis_options_yaml=U); o('sub_excluded',A+'  exclude: [lib/src/**]\n',lib__src__analysis_options_yaml=U); o('sub_hidden','',**{'.hid__analysis_options_yaml':U}); o('sub_build','',build__analysis_options_yaml=U)
S=A+'  errors:\n    %s: %s\n'
for c,x in (('undefined_lint',U),('unsupported_value',R+'    avoid_print: 1\n'),('included_file_warning','include: a.yaml\n')):
    for v in ('ignore','error','info'): o('self_%s_%s'%(c[:9],v),x+S%(c,v),**({'a_yaml':U} if x.startswith('inc') else {}))
o('self_ignored_by_include','include: a.yaml\n'+U,a_yaml=S%('undefined_lint','ignore')); o('self_cannot',U+S%('undefined_lint','ignore')+'  cannot-ignore: [undefined_lint]\n')
o('conf_sub',P+'  a: ^1.0.0\n  b: any\n',lib__analysis_options_yaml=P+'  a: ^2.0.0\n  b: any\n'); o('conf_include','include: a.yaml\n'+P+'  a: ^1.0.0\n',a_yaml=P+'  a: ^2.0.0\n'); o('conf_sub_include','include: a.yaml\nplugins:\n  c: any\n',a_yaml=P+'  a: ^2.0.0\n',lib__analysis_options_yaml=P+'  a: ^1.0.0\n'); o('plugin_sub',P+'  a: any\n',lib__analysis_options_yaml='linter: {}\n'); o('plugin_sub_only','',lib__analysis_options_yaml=P+'  a: any\n')
o('uri_escape','include: "%61.yaml"\n',a_yaml=U); o('uri_query','include: "a.yaml?x"\n',a_yaml=U); o('uri_fragment','include: "a.yaml#x"\n',a_yaml=U); o('uri_scheme','include: "b:a.yaml"\n',a_yaml=U); o('uri_absolute','include: /nope/a.yaml\n'); o('uri_file','include: file:///nope/a.yaml\n'); o('uri_package','include: package:uri_package/a.yaml\n',lib__a_yaml=U); o('uri_package_escape','include: package:uri_package_escape/%61.yaml\n',lib__a_yaml=U); o('uri_dot','include: ././a.yaml\n',a_yaml=U); o('uri_empty','include: ""\n'); o('uri_slash','include: a.yaml/\n',a_yaml=U)
o('unicode','linter:\n  rules:\n    - "\u00e9\U0001f600_rule"\n    - no_such\n'); o('unicode_included','include: a.yaml\n',a_yaml='# \u00e9\U0001f600\n'+U)
o('null_in_list',R+'    -\n    - avoid_print\n'); o('null_comment',A+'  errors:\n    dead_code: # c\n    todo: ignore\n'); o('null_flow','analyzer: {errors: {dead_code: , todo: ignore}}\n'); o('null_flow_key','analyzer: {errors: {dead_code, todo: ignore}}\n'); o('block_map',A+'  exclude:\n    a: b\n    c: d\nlinter:\n'); o('block_list','analyzer:\n  - a\n  - b\nlinter:\n'); o('block_map_null',A+'  exclude:\n    a: b\n    c:\nlinter:\n'); o('block_text','analyzer: |\n  a\n  b\nlinter:\n'); o('anchor',A+'  errors: &x\n    nope: ignore\n  exclude: *x\n')
if __name__=='__main__':
    for n,fs in C.items():
        d='w/'+n; os.makedirs(d+'/lib',exist_ok=True)
        fs=dict(fs,**{'pubspec.yaml':'name: %s\nenvironment:\n  sdk: ^3.6.0\n'%n.lower(),'lib/a.dart':'int f() => 1;\n','.dart_tool/package_config.json':'{"configVersion":2,"packages":[{"name":"%s","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}\n'%n.lower()})
        for f,t in fs.items(): os.makedirs(os.path.dirname(d+'/'+f),exist_ok=True); open(d+'/'+f,'w').write(t)
    print(len(C),'cells')
