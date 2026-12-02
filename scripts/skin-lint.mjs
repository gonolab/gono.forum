// Reads the built-in skins' stylesheets beside the core's and reports what a skin repeats or no longer needs
// (docs/skin-development.md, "Checking a change"). The skin checker (`gono-forum-cli skin check`) says what a skin may
// not write; this says what it need not write. Nothing is changed.
//
//   dead      a reset (no border, ground, shadow or corners; overflow shown) of something neither the core nor the
//             skin draws on that element, left over from a look the core has since dropped
//   same      a declaration the core makes with the same selector, media query and value, where no other rule of the
//             skin or the core sets that property on the element: the skin layer adds nothing
//   restated  the same, beside other rules for that property: often needed, since any rule of the skin beats every rule
//             of the core (docs/skins.md, "Cascade layers"); listed with --all
//   twice     one selector setting a property again in the same media query, so the earlier value is never used
//   sr-only   a rule that hides something the way .sr-only does but lacks one of its declarations, or a second such
//             rule in the same media query (one rule lists every selector)
//   shared    a declaration two or more skins make alike: a candidate for the core's default look (docs/skins.md,
//             "What the built-in skins share"); listed with --all, counted otherwise
//
//   node scripts/skin-lint.mjs                      every built-in skin with a stylesheet
//   node scripts/skin-lint.mjs --skins "ledger"     some of them (shared still compares all)
//   node scripts/skin-lint.mjs --all                also restated and shared
//   node scripts/skin-lint.mjs --strict             exit 1 when there is a dead, same, twice or sr-only finding
//
// It is a report to read, not proof. Which classes, tags and attributes meet on one element is read from the
// templates and from the markup the Rust sources and scripts write. An element a script builds from parts is not
// known here, and a finding about one is left out rather than guessed; nor is a state a script sets later (a class or
// an attribute no markup writes), so a reset that only undoes such a state's look counts as dead. A rule without a
// class of its own (`.rows > * + *`, `.prose pre`) is taken to reach the elements of the block its selector names.
// Before removing what it lists, compare the pages (docs/skin-development.md, "Checking a change").
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const web = join(root, 'apps/web');
const args = process.argv.slice(2);
const option = (name) => {
  const at = args.indexOf(`--${name}`);
  return at < 0 ? null : (args[at + 1] ?? '');
};
const all = args.includes('--all');
const strict = args.includes('--strict');

// ---------------------------------------------------------------------------------------------------------------
// Reading stylesheets
// ---------------------------------------------------------------------------------------------------------------

/** Comments replaced by spaces of the same length (line breaks kept), so offsets still name source lines. */
function blank(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, (comment) => comment.replace(/[^\n]/g, ' '));
}

/** The end of the string that opens at `at`. */
function stringEnd(text, at) {
  const end = text.indexOf(text[at], at + 1);
  if (end < 0) throw new Error('unclosed string');
  return end + 1;
}

/** Splits at `separator` outside brackets and quotes; each part with the offset it starts at. */
function splitTop(text, separator) {
  const parts = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i += 1) {
    const c = text[i];
    if (c === '"' || c === "'") {
      i = stringEnd(text, i) - 1;
    } else if (c === '(' || c === '[') {
      depth += 1;
    } else if (c === ')' || c === ']') {
      depth -= 1;
    } else if (c === separator && depth === 0) {
      parts.push([text.slice(start, i), start]);
      start = i + 1;
    }
  }
  parts.push([text.slice(start), start]);
  return parts;
}

const tidy = (text) => text.trim().replace(/\s+/g, ' ');

/**
 * Every declaration of a stylesheet, one entry per selector of its rule:
 * { file, line, media, rule (the rule's whole selector list), selector, property, value }.
 * Rules inside @media carry the query; other at-rules (@property, @import) hold no rules of elements.
 */
function read(file) {
  const text = blank(readFileSync(file, 'utf8'));
  const starts = [0];
  for (let i = 0; i < text.length; i += 1) if (text[i] === '\n') starts.push(i + 1);
  const lineOf = (offset) => {
    let low = 0;
    let high = starts.length - 1;
    while (low < high) {
      const middle = (low + high + 1) >> 1;
      if (starts[middle] <= offset) low = middle;
      else high = middle - 1;
    }
    return low + 1;
  };
  const name = relative(root, file);
  const found = [];
  const walk = (from, to, media) => {
    let start = from;
    let i = from;
    while (i < to) {
      const c = text[i];
      if (c === '"' || c === "'") {
        i = stringEnd(text, i);
      } else if (c === ';') {
        start = i + 1;
        i += 1;
      } else if (c === '{') {
        let depth = 1;
        let j = i + 1;
        while (depth > 0) {
          if (j >= to) throw new Error(`${name}: unclosed block`);
          const d = text[j];
          if (d === '"' || d === "'") {
            j = stringEnd(text, j);
            continue;
          }
          if (d === '{') depth += 1;
          if (d === '}') depth -= 1;
          j += 1;
        }
        const prelude = tidy(text.slice(start, i));
        if (prelude.startsWith('@media')) {
          walk(i + 1, j - 1, media ? `${media} and ${prelude.slice(6).trim()}` : prelude);
        } else if (!prelude.startsWith('@')) {
          const selectors = splitTop(prelude, ',').map(([part]) => tidy(part)).filter(Boolean);
          for (const [part, offset] of splitTop(text.slice(i + 1, j - 1), ';')) {
            const colon = part.indexOf(':');
            if (colon < 0 || !part.trim()) continue;
            const lead = part.length - part.trimStart().length;
            const entry = {
              file: name,
              line: lineOf(i + 1 + offset + lead),
              media,
              rule: selectors.join(', '),
              property: part.slice(0, colon).trim().toLowerCase(),
              value: tidy(part.slice(colon + 1)),
            };
            for (const selector of selectors) found.push({ ...entry, selector });
          }
        }
        i = j;
        start = j;
      } else {
        i += 1;
      }
    }
  };
  walk(0, text.length, '');
  return found;
}

// ---------------------------------------------------------------------------------------------------------------
// Selectors
// ---------------------------------------------------------------------------------------------------------------

/** `text` without the functional pseudo-classes named, brackets and all: `:not(.a):has(> b)` → ``. */
function without(text, names) {
  let out = '';
  let i = 0;
  while (i < text.length) {
    const name = names.find((candidate) => text.startsWith(`:${candidate}(`, i));
    if (!name) {
      out += text[i];
      i += 1;
      continue;
    }
    let depth = 0;
    let j = i + name.length + 1;
    for (; j < text.length; j += 1) {
      if (text[j] === '(') depth += 1;
      if (text[j] === ')') {
        depth -= 1;
        if (depth === 0) break;
      }
    }
    i = j + 1;
  }
  return out;
}

const subjects = new Map();
const classesIn = (text) => [...text.matchAll(/\.(-?[_a-zA-Z][\w-]*)/g)].map((match) => match[1]);
const ELSEWHERE = ['not', 'has', 'nth-child', 'nth-last-child', 'nth-of-type', 'dir', 'lang'];

/**
 * The element a selector names, from its last compound: its classes (those inside :is() and :where() are
 * alternatives and all count; :not() and :has() describe something else), the tags and attributes it names, its
 * pseudo-element, and `context`, the classes of the compounds before it.
 */
function subject(selector) {
  const known = subjects.get(selector);
  if (known) return known;
  const compounds = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < selector.length; i += 1) {
    const c = selector[i];
    if (c === '(' || c === '[') depth += 1;
    else if (c === ')' || c === ']') depth -= 1;
    else if (depth === 0 && (c === ' ' || c === '>' || c === '+' || c === '~')) {
      if (i > start) compounds.push(selector.slice(start, i));
      start = i + 1;
    }
  }
  if (start < selector.length) compounds.push(selector.slice(start));
  const last = compounds.pop() ?? '';
  const positive = without(last, ELSEWHERE);
  const plain = positive.replace(/\[[^\]]*\]/g, '');
  const found = {
    classes: [...new Set(classesIn(plain))],
    // A type selector opens the compound or an alternative of :is() / :where().
    tags: new Set([...plain.matchAll(/(?:^|[(,]\s*)([a-z][a-z0-9]*)/g)].map((match) => match[1])),
    attributes: [...positive.matchAll(/\[\s*([a-zA-Z_][\w-]*)/g)].map((match) => match[1]),
    universal: plain.startsWith('*'),
    pseudo: /::([a-z-]+)/.exec(last)?.[1] ?? '',
    // Asks for a state of pointing or focus. With nothing else in the compound, as in :where(:focus-visible), only
    // what a reader can point at or focus is meant.
    interactive: /:(hover|focus|focus-visible|focus-within|active|disabled)\b/.test(last),
    context: new Set(compounds.flatMap((compound) => classesIn(without(compound, ELSEWHERE).replace(/\[[^\]]*\]/g, '')))),
  };
  subjects.set(selector, found);
  return found;
}

/** The properties that belong together: one of them written by a rule changes what another shows. */
function family(property) {
  if (/^border(-(top|right|bottom|left|start|end)){2}-radius$|^border-radius$/.test(property)) return 'radius';
  if (/^border(-|$)/.test(property) && !property.startsWith('border-image') && !/spacing|collapse/.test(property)) return 'border';
  if (/^background(-|$)/.test(property)) return 'background';
  if (property === 'box-shadow') return 'shadow';
  if (/^overflow(-[xy]|-block|-inline)?$/.test(property)) return 'overflow';
  for (const group of ['padding', 'margin', 'inset', 'outline', 'font', 'gap', 'flex', 'grid', 'text-decoration', 'list-style', 'transition', 'animation']) {
    if (property === group || property.startsWith(`${group}-`)) return group;
  }
  if (property === 'row-gap' || property === 'column-gap') return 'gap';
  if (/^(inline|block)-size$|^(min|max)-(inline|block)-size$/.test(property)) return property;
  return property;
}

const RESETS = {
  border: /^(0|none|0 none|none 0)$/,
  background: /^(none|transparent)$/,
  shadow: /^none$/,
  radius: /^0$/,
  overflow: /^visible$/,
};

// ---------------------------------------------------------------------------------------------------------------
// Markup: which classes meet on one element, and on which tags
// ---------------------------------------------------------------------------------------------------------------

function files(dir, extension, out = []) {
  if (!existsSync(dir)) return out;
  for (const entry of readdirSync(dir)) {
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) files(path, extension, out);
    else if (path.endsWith(extension)) out.push(path);
  }
  return out;
}

const together = new Map(); // class → the classes written with it on one element
const tagsOf = new Map(); // class → the tags it is written on ('' where the tag is not known)
const holders = new Map(); // attribute → the classes of the elements that carry it

function meet(classes, tag, attributes = []) {
  for (const name of classes) {
    if (!together.has(name)) together.set(name, new Set());
    if (!tagsOf.has(name)) tagsOf.set(name, new Set());
    tagsOf.get(name).add(tag);
    for (const other of classes) together.get(name).add(other);
  }
  for (const attribute of attributes) {
    if (!holders.has(attribute)) holders.set(attribute, new Set());
    for (const name of classes) holders.get(attribute).add(name);
  }
}

const classNames = (value) => value.split(/\s+/).filter((name) => /^-?[_a-zA-Z][\w-]*$/.test(name));

/** The elements of a template. Template tags and expressions add or leave out classes and attributes; every one a
    branch may write counts. */
function scanTemplate(text) {
  const markup = text.replace(/\{#[\s\S]*?#\}|\{%[\s\S]*?%\}|\{\{[\s\S]*?\}\}/g, ' ');
  for (const [, tag, rest] of markup.matchAll(/<([a-z][a-z0-9]*)\b([^<>]*)>/g)) {
    const classes = classNames(/\bclass="([^"]*)"/.exec(rest)?.[1] ?? '');
    const attributes = [...rest.replace(/"[^"]*"/g, '""').matchAll(/(?:^|\s)([a-zA-Z_][\w:.-]*)/g)].map((match) => match[1]);
    if (classes.length || attributes.length) meet(classes, tag, attributes);
  }
}

/** The class attributes in strings of Rust and script sources (quotes may be escaped). */
function scanStrings(text) {
  for (const match of text.matchAll(/\bclass=\\?"((?:[^"\\]|\\(?!"))*)\\?"/g)) {
    const classes = classNames(match[1].replace(/\$\{.*?\}|\{[^{}]*\}/g, ' '));
    const open = text.lastIndexOf('<', match.index);
    const tag = open < 0 ? '' : (/^<([a-z][a-z0-9]*)/.exec(text.slice(open, open + 40))?.[1] ?? '');
    if (classes.length) meet(classes, tag);
  }
}

for (const file of files(join(web, 'templates'), '.html')) scanTemplate(readFileSync(file, 'utf8'));
for (const file of [
  ...files(join(web, 'src'), '.rs'),
  ...files(join(web, 'static/js'), '.js').filter((file) => !file.includes('/vendor/')),
  ...files(join(web, 'frontend'), '.js'),
]) {
  scanStrings(readFileSync(file, 'utf8'));
}

// Elements the browser draws a border, ground or corners for by itself: a reset on one of them does something.
const BROWSER_DRAWN = new Set(['button', 'input', 'select', 'textarea', 'fieldset', 'summary', 'details', 'hr', 'table', 'th', 'td', 'img', 'iframe', 'progress', 'meter', 'dialog', 'mark', 'kbd', 'legend']);
const POINTED_AT = new Set(['a', 'button', 'input', 'select', 'textarea', 'summary', 'label']);
/** The block of a class name: `row-meta` of `row-meta__time`, `rows` of `rows--topics`. */
const block = (name) => name.split('__')[0].split('--')[0];

/** What is known of the element a selector names; null when the markup scan does not know it. */
function element(selector) {
  const named = subject(selector);
  if (named.pseudo || named.universal || !named.classes.length) return null;
  if (named.classes.some((name) => !together.has(name))) return null;
  const classes = new Set();
  const tags = new Set(named.tags);
  for (const name of named.classes) {
    for (const other of together.get(name)) classes.add(other);
    if (!named.tags.size) for (const tag of tagsOf.get(name)) tags.add(tag);
  }
  return { classes, tags, blocks: new Set([...classes].map(block)), context: named.context };
}

/** Whether a declaration's selector may name the element. */
function reaches(declaration, target) {
  const named = subject(declaration.selector);
  if (named.pseudo) return false;
  if (named.classes.length) return named.classes.some((name) => target.classes.has(name));
  // No class of its own: its tag or attribute must fit, and the element must belong to a block its selector names.
  if (named.tags.size) {
    if (!target.tags.has('') && ![...named.tags].some((tag) => target.tags.has(tag))) return false;
  } else if (named.attributes.length) {
    if (!named.attributes.some((attribute) => [...(holders.get(attribute) ?? [])].some((name) => target.classes.has(name)))) return false;
  } else if (named.interactive && !named.universal) {
    if (![...target.tags].some((tag) => tag === '' || POINTED_AT.has(tag))) return false;
  }
  if (!named.context.size) return true;
  return [...named.context].some((name) => target.classes.has(name) || target.blocks.has(block(name)) || target.context.has(name));
}

// ---------------------------------------------------------------------------------------------------------------
// The stylesheets
// ---------------------------------------------------------------------------------------------------------------

const styles = join(web, 'frontend/styles');
const core = [...readFileSync(join(styles, 'index.css'), 'utf8').matchAll(/@import\s+"\.\/([^"]+)";/g)]
  .flatMap((match) => read(join(styles, match[1])));
const skinsDir = join(web, 'skins');
const every = readdirSync(skinsDir).filter((id) => existsSync(join(skinsDir, id, 'skin.css'))).sort();
const wanted = option('skins')?.split(/[\s,]+/).filter(Boolean) ?? every;
for (const id of wanted) {
  if (!every.includes(id)) {
    console.error(`no built-in skin "${id}" with a stylesheet (there are: ${every.join(', ')})`);
    process.exit(2);
  }
}
const skins = new Map(every.map((id) => [id, read(join(skinsDir, id, 'skin.css'))]));

const exact = (d) => `${d.media}\n${d.selector}\n${d.property}\n${d.value}`;
const coreExact = new Map();
for (const declaration of core) if (!coreExact.has(exact(declaration))) coreExact.set(exact(declaration), declaration);
const where = (d) => `${d.file}:${d.line}`;
const shown = (d) => `${d.media ? `${d.media} ` : ''}${d.selector} { ${d.property}: ${d.value} }`;

const findings = [];
const report = (kind, declaration, note = '') => findings.push({ kind, declaration, note });

for (const id of wanted) {
  const own = skins.get(id);

  // same and restated. A copy of a core declaration adds nothing unless another rule is in play: one of the skin's,
  // which would beat the core's without the copy, or another of the core's, which the copy beats. Copies only count
  // as "another rule of the skin" while they are needed themselves, so a block copied whole is reported whole.
  const copies = own.filter((d) => coreExact.has(exact(d)));
  const needed = new Set();
  const rival = (copy, other) => other !== copy && family(other.property) === family(copy.property)
    && !(other.media === copy.media && other.rule === copy.rule && other.property === copy.property && other.value === copy.value)
    && sameElement(copy, other);
  function sameElement(a, b) {
    const target = element(a.selector);
    if (target) return reaches(b, target);
    // An element the markup scan does not know: only the same selector, states aside, is taken for the same element.
    const bare = (selector) => without(selector, ['not', 'has', 'is', 'where']).replace(/:[a-z-]+|\[[^\]]*\]/g, '');
    return bare(a.selector) === bare(b.selector);
  }
  const coreRivals = new Map(copies.map((copy) => [copy, core.some((other) => exact(other) !== exact(copy) && rival(copy, other))]));
  let changed = true;
  while (changed) {
    changed = false;
    for (const copy of copies) {
      if (needed.has(copy)) continue;
      if (own.some((other) => rival(copy, other) && (!copies.includes(other) || needed.has(other)))) {
        needed.add(copy);
        changed = true;
      }
    }
  }
  for (const copy of copies) {
    const origin = `the core's ${where(coreExact.get(exact(copy)))}`;
    if (needed.has(copy)) report('restated', copy, `${origin}; beside the skin's own rules for ${family(copy.property)}`);
    else if (coreRivals.get(copy)) report('restated', copy, `${origin}; the core has other rules for ${family(copy.property)} there, which this beats`);
    else report('same', copy, origin);
  }

  // dead: a reset of a border, ground, shadow, corner or clipping that nothing draws.
  for (const declaration of own) {
    const group = family(declaration.property);
    if (!RESETS[group]?.test(declaration.value)) continue;
    if (/-(color|style|image|clip|origin|position|repeat|size|attachment)$/.test(declaration.property)) continue;
    const target = element(declaration.selector);
    if (!target || [...target.tags].some((tag) => tag === '' || BROWSER_DRAWN.has(tag))) continue;
    const draws = (other) => other !== declaration && family(other.property) === group
      && !RESETS[group].test(other.value) && reaches(other, target);
    if (core.some(draws) || own.some(draws)) continue;
    report('dead', declaration, `neither the core nor the skin sets ${group} on that element`);
  }

  // twice: the same selector list setting a property again in the same media query.
  const seen = new Map();
  for (const declaration of own) {
    const key = `${declaration.media}\n${declaration.rule}\n${declaration.selector}\n${declaration.property}`;
    const earlier = seen.get(key);
    if (earlier) {
      report('twice', earlier, earlier.value === declaration.value
        ? `written again at line ${declaration.line}`
        : `line ${declaration.line} sets ${declaration.value}`);
    }
    seen.set(key, declaration);
  }

  // sr-only: what .sr-only declares (guards.css), which a skin repeats to hide something from sight only, in one rule
  // per media query that lists every selector (docs/skins.md, "Text for screen readers only").
  const SR_ONLY = [['position', 'absolute'], ['inline-size', '1px'], ['block-size', '1px'], ['padding', '0'], ['overflow', 'hidden'], ['white-space', 'nowrap']];
  const hiding = own.filter((d) => d.property === 'clip-path' && d.value === 'inset(50%)');
  const firstByMedia = new Map();
  for (const declaration of hiding) {
    const first = firstByMedia.get(declaration.media);
    if (!first) firstByMedia.set(declaration.media, declaration);
    else if (first.line !== declaration.line) report('sr-only', declaration, `a second rule hiding this way in the same media query (the first at line ${first.line}): add its selectors to that one`);
  }
  for (const declaration of hiding) {
    const inRule = own.filter((d) => d.media === declaration.media && d.rule === declaration.rule && d.selector === declaration.selector);
    const target = element(declaration.selector);
    const missing = SR_ONLY.filter(([property, value]) => !inRule.some((d) => d.property === property && d.value === value)
      // Another rule of the skin for that element may bring it (a column that is already absolute, say).
      && !(target && own.some((d) => d.property === property && d.value === value && (!d.media || d.media === declaration.media) && reaches(d, target))));
    if (missing.length) report('sr-only', declaration, `without ${missing.map(([property, value]) => `${property}: ${value}`).join(', ')}`);
  }
}

// shared: the same selector, media query, property and value in two or more skins.
const writers = new Map();
for (const [id, own] of skins) {
  for (const declaration of own) {
    const key = exact(declaration);
    if (!writers.has(key)) writers.set(key, new Map());
    if (!writers.get(key).has(id)) writers.get(key).set(id, declaration);
  }
}
const dead = new Set(findings.filter((finding) => finding.kind === 'dead' || finding.kind === 'same').map((finding) => exact(finding.declaration)));
const shared = [...writers].filter(([key, by]) => by.size > 1 && !dead.has(key) && wanted.some((id) => by.has(id)));

// ---------------------------------------------------------------------------------------------------------------
// The report
// ---------------------------------------------------------------------------------------------------------------

const STRICT = ['dead', 'same', 'twice', 'sr-only'];
const kinds = all ? [...STRICT, 'restated'] : STRICT;
const once = new Set();
for (const kind of kinds) {
  const list = findings.filter((finding) => finding.kind === kind).filter((finding) => {
    const key = `${kind}\n${where(finding.declaration)}\n${finding.declaration.selector}\n${finding.note}`;
    return !once.has(key) && once.add(key);
  });
  if (!list.length) continue;
  console.log(`\n${kind} (${list.length})`);
  for (const { declaration, note } of list) console.log(`  ${where(declaration)}  ${shown(declaration)}${note ? `\n      ${note}` : ''}`);
}
if (all && shared.length) {
  console.log(`\nshared (${shared.length})`);
  const bySelector = new Map();
  for (const [, by] of shared) {
    const first = [...by.values()][0];
    const key = `${first.media ? `${first.media} ` : ''}${first.selector}  [${[...by.keys()].join(', ')}]`;
    if (!bySelector.has(key)) bySelector.set(key, []);
    bySelector.get(key).push(`${first.property}: ${first.value}`);
  }
  for (const [key, list] of bySelector) console.log(`  ${key}\n      ${list.join('; ')}`);
}

const count = (kind) => findings.filter((finding) => finding.kind === kind).length;
const total = STRICT.reduce((sum, kind) => sum + count(kind), 0);
console.log(`\n${wanted.join(', ')}: ${STRICT.map((kind) => `${count(kind)} ${kind}`).join(', ')}; ${count('restated')} restated, ${shared.length} shared${all ? '' : ' (--all lists them)'}`);
if (strict && total) process.exit(1);
