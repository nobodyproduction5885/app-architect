import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import vm from 'node:vm';

const html = readFileSync(new URL('../tools/concept-review.html', import.meta.url), 'utf8');
const start = html.indexOf('function validateComparison(raw)');
const end = html.indexOf('const el=', start);
assert.ok(start > 0 && end > start, 'expected source validation functions');
const {validateComparison, validateConcept} = vm.runInNewContext(
  '(function(){' + html.slice(start, end) +
  ';return {validateComparison,validateConcept};})()',
);
const base = {
  schema_version:1,kind:'concept_proposal',approval_state:'proposal_only',
  intent:{project_name:'Synthetic'},
  proposal:{geometry_unit:'mm',represented_floors:1,requested_floors:2,name:'Fictional'},
  review:{fabrication_ready:false,code_compliance_checked:false,
    structural_safety_checked:false,requires_review:true,room_overlap_pairs:[]},
  rooms:[{id:'r1',level_index:0,name:'Untrusted <script>',x_mm:0,y_mm:0,
    width_mm:1000,height_mm:2000,area_sqm:2}],
  warnings:['Not approved'],
};
const option=(variant_index)=>({variant_index,proposal_name:'Fictional',
  room_area_sqm:2,illustrative_cost_usd:100,heuristic_fit_score:0.5,
  overlap_pair_count:0,constraint_coverage:{nonapproval_notice:'Not solved'},warnings:['Unassessed']});
test('accepts only v1 nonapproved conceptual geometry',()=>{
  assert.equal(validateConcept(base).rooms.length,1);
  for(const bad of [{...base,schema_version:2},{...base,approval_state:'approved'},
    {...base,review:{...base.review,fabrication_ready:true}},
    {...base,proposal:{...base.proposal,represented_floors:2}}])
    assert.throws(()=>validateConcept(bad));
});
test('rejects inconsistent areas and unsupported room records',()=>{
  assert.throws(()=>validateConcept({...base,rooms:[{...base.rooms[0],area_sqm:9}]}));
  assert.throws(()=>validateConcept({...base,rooms:[base.rooms[0],base.rooms[0]]}));
  assert.throws(()=>validateConcept({...base,rooms:[{...base.rooms[0],width_mm:NaN}]}));
  assert.throws(()=>validateConcept({...base,rooms:[{...base.rooms[0],x_mm:1e20}]}));
});
test('requires exactly three uniquely indexed numeric comparisons',()=>{
  assert.equal(validateComparison([option(2),option(0),option(1)])[0].variant_index,0);
  assert.throws(()=>validateComparison([option(0),option(0),option(1)]));
  assert.throws(()=>validateComparison([option(0),option(1)]));
  assert.throws(()=>validateComparison([option(0),option(1),{...option(2),room_area_sqm:Infinity}]));
});
test('offline DOM rendering avoids innerHTML and network access',()=>{
  assert.match(html,/connect-src 'none'/);
  assert.match(html,/default-src 'none'/);
  assert.doesNotMatch(html,/innerHTML\s*=/);
  assert.doesNotMatch(html,/\bfetch\s*\(|XMLHttpRequest|WebSocket/);
  assert.match(html,/textContent/);
  assert.match(html,/createElementNS/);
  assert.match(html,/Only one conceptual 2D level/);
});

const briefStart = html.indexOf('function validateBrief(value)');
const briefEnd = html.indexOf('function renderBriefSpaces(){', briefStart);
assert.ok(briefStart > 0 && briefEnd > briefStart);
const validateBrief = vm.runInNewContext(
  '(function(){' + html.slice(briefStart, briefEnd) + ';return validateBrief;})()',
);
const example = JSON.parse(readFileSync(new URL('../examples/design_intent.json', import.meta.url), 'utf8'));

test('validates Rust-compatible brief imports and supports legacy briefs', () => {
  assert.equal(validateBrief(example).room_program.spaces.length, 4);
  assert.equal(validateBrief({...example, room_program:undefined}).project_name, example.project_name);
  for(const style of ['Modern','Traditional','Industrial','Minimalist','Contemporary','Colonial','Mediterranean']){
    assert.equal(validateBrief({...example,parameters:{...example.parameters,style}}).parameters.style,style);
  }
});
test('brief editor rejects unsupported style, floor limits, bad budget and space IDs', () => {
  const alterations = [
    { ...example, parameters:{...example.parameters,style:'Sustainable'} },
    { ...example, parameters:{...example.parameters,floor_count:101} },
    { ...example, parameters:{...example.parameters,budget:0} },
    { ...example, room_program:{...example.room_program, spaces:example.room_program.spaces.map((x,i)=>i?x:{...x,space_id:'invalid id'})} },
    { ...example, room_program:{...example.room_program, spaces:example.room_program.spaces.map((x,i)=>i?x:{...x,max_area_sqm:20})} },
  ];
  for(const altered of alterations) assert.throws(()=>validateBrief(altered));
});
test('brief editor rejects missing, self-referential and contradictory relationships', () => {
  const original=example.room_program;
  for(const bad of [
    [{from_space_id:'unknown',to_space_id:'storage',kind:'prefer_adjacent'}],
    [{from_space_id:'workshop',to_space_id:'workshop',kind:'prefer_adjacent'}],
    [...original.relationships,{from_space_id:'storage',to_space_id:'workshop',kind:'prefer_separate'}],
  ]) {
    assert.throws(()=>validateBrief({...example,room_program:{...original,relationships:bad}}));
  }
});
test('offline editor requires explicit download and does not send requests or overwrite source', () => {
  assert.match(html,/architect-reviewed-brief.json/);
  assert.match(html,/createObjectURL\(new Blob/);
  assert.match(html,/Use Rust compare-concepts and validate-contract/);
  assert.match(html,/original file is untouched/i);
  assert.doesNotMatch(html,/\bfetch\s*\(|XMLHttpRequest|WebSocket/);
});

const floorPlanEnd=html.indexOf('function renderRequestedFloors(){',briefStart);
assert.ok(floorPlanEnd > html.indexOf('function summarizeRequestedLevels(brief)', briefStart) && floorPlanEnd < briefEnd);
const summarizeRequestedLevels=vm.runInNewContext(
  '(function(){'+html.slice(briefStart,floorPlanEnd)+
  ';return summarizeRequestedLevels;})()',
);
test('conceptual preferred-level grouping keeps requested floors separate from represented geometry',()=>{
  const input=structuredClone(example);
  input.parameters.floor_count=2;
  input.room_program.spaces[0].preferred_level_index=1;
  input.room_program.spaces[1].preferred_level_index=0;
  const snapshot=JSON.stringify(input);
  const report=summarizeRequestedLevels(input);
  assert.equal(report.representedConceptFloors,1);
  assert.equal(report.requestedFloors,2);
  assert.equal(report.levels[1].requestedNetAreaSqm,55);
  assert.equal(report.levels[0].requestedNetAreaSqm,25);
  assert.equal(report.unassignedSpaceIds.length,2);
  assert.match(report.caveat,/not a floor plan|No floor allocation/i);
  assert.equal(JSON.stringify(input),snapshot);
});
test('overcommitted requested net area is marked as a conflict without pretending a solve',()=>{
  const input=structuredClone(example);
  input.parameters.area=50;
  const report=summarizeRequestedLevels(input);
  assert.equal(report.targetNetAreaSqm,110);
  assert.equal(report.exceedsOverallArea,true);
  assert.equal(report.representedConceptFloors,1);
});
test('legacy briefs and out-of-bounds requests fail clearly',()=>{
  const legacy=structuredClone(example);
  delete legacy.room_program;
  assert.equal(summarizeRequestedLevels(legacy).hasNamedProgram,false);
  const invalid=structuredClone(example);
  invalid.room_program.spaces[0].preferred_level_index=2;
  assert.throws(()=>summarizeRequestedLevels(invalid));
});

const historyStart = html.indexOf('function createBriefHistory(initial)');
const historyEnd = html.indexOf('let workingBrief = null, briefHistory = null;', historyStart);
assert.ok(historyStart > 0 && historyEnd > historyStart);
const createBriefHistory = vm.runInNewContext(
  '(function(){' + html.slice(historyStart, historyEnd) + ';return createBriefHistory;})()',
);

test('brief editor history is bounded and does not mutate original data', () => {
  const original = { project_name: 'Local only', nested: { value: 1 } };
  const history = createBriefHistory(original);
  original.nested.value = 999;
  assert.equal(history.current().nested.value, 1);
  for (let value = 1; value <= 70; value += 1) history.commit({ value });
  for (let value = 0; value < 50; value += 1) history.undo();
  assert.equal(history.current().value, 20);
  assert.equal(history.canUndo(), false);
});

test('brief undo, redo, duplicate no-op and redo invalidation are deterministic', () => {
  const history = createBriefHistory({ floor_count: 1 });
  assert.equal(history.canUndo(), false);
  assert.equal(history.commit({ floor_count: 1 }), false);
  history.commit({ floor_count: 2 });
  assert.equal(history.undo().floor_count, 1);
  assert.equal(history.redo().floor_count, 2);
  history.undo();
  history.commit({ floor_count: 3 });
  assert.equal(history.canRedo(), false);
  assert.equal(history.current().floor_count, 3);
});

test('editor binds every field to in-memory history and export does not modify the brief', () => {
  assert.match(html, /id="brief-undo"/);
  assert.match(html, /id="brief-redo"/);
  assert.match(html, /recordBriefEdit\(\)/);
  assert.match(html, /workingBrief=briefHistory\[direction\]\(\)/);
  assert.match(html, /validateBrief\(workingBrief\);/);
  const exportStart = html.indexOf("document.getElementById('brief-export').addEventListener");
  const exportScript = html.slice(exportStart);
  assert.doesNotMatch(exportScript, /workingBrief\.project_name\s*=/);
  assert.doesNotMatch(exportScript, /workingBrief\.parameters\.style\s*=/);
});
