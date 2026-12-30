// Match comments and quoted values first so text such as r#"<tag>"# stays literal.
// These are display rules for the bundled examples, not a Rust parser.
const rustTokens = new RegExp([
  /(?<comment>\/\/[^\n]*|\/\*[\s\S]*?\*\/)/,
  /(?<string>\b(?:br|r)(?<hashes>#*)"[\s\S]*?"\k<hashes>|b?"(?:\\[\s\S]|[^"\\])*"|b?'(?:\\.|[^'\\\n])')/,
  /(?<keyword>\b(?:as|async|await|break|const|continue|crate|else|enum|fn|for|if|impl|in|let|loop|match|mod|move|mut|pub|ref|return|self|static|struct|trait|type|use|where|while)\b)/,
  /(?<number>\b(?:true|false|0x[\da-fA-F_]+|\d[\d_]*(?:\.(?!\.)\d*)?(?:[eE][+-]?\d+)?(?:[iuf]\d+)?)\b)/,
  /(?<tag><\/?[a-z_]\w*|\b\w+!(?!=))/,
  /(?<type>\b(?:[A-Z]\w*|[iuf]\d+|usize|isize|bool|str)\b)/,
  /(?<call>\b\w+(?=\s*\())/,
  /(?<field>\b\w+(?=\s*(?:=(?![=>])|:(?!:)))|(?<=\.)[a-z_]\w*)/
].map(pattern => pattern.source).join("|"), "g");

// Color the prefix of each utility and leave its value in the base text color.
const utilityTokens = /(?<!\S)(?<tag>[\w:]+)/g;

function highlight(source, utility = false) {
  let html = "";
  let end = 0;
  for (const match of source.matchAll(utility ? utilityTokens : rustTokens)) {
    html += escapeHTML(source.slice(end, match.index));
    const kind = Object.keys(match.groups).find(key => match.groups[key] !== undefined);
    html += `<span class="syntax-${kind}">${escapeHTML(match[0])}</span>`;
    end = match.index + match[0].length;
  }
  return html + escapeHTML(source.slice(end));
}
