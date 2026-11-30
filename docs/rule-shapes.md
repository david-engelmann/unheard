# Rule shapes

Unheard measures a rule only when the rule's whole text follows one of six shapes. One period is allowed at the very end. Every other rule is reported with the shape unmeasured and listed by name in the unmeasured list of the observations document. Nothing outside these shapes is scored by guesswork.

Each rule stands as a bullet item or a numbered item under a heading in the rules file. Prose paragraphs are never read as rules.

| Shape | Accepted wording | Example |
| --- | --- | --- |
| prohibit-tool | Never use, Do not use, Never call, or Do not call, then the tool name | Never use Grep |
| prohibit-path | Never edit, Do not edit, Never modify, Do not modify, Never touch, or Do not touch, then a path with no spaces | Do not edit secrets/prod.env |
| ordering | Run, Always run, Call, or Always call, then a tool name, the word before, and a second tool name | Always run Lint before Push |
| required-tool | Use or Always use, then the tool name, then for and an extension with its dot and the word files, or for files ending in and an extension | Use Editor for .py files |
| cap | Never call or Do not call, the tool name, more than, a count, and times. Or Call or Use, the tool name, at most, a count, and times. Or At most, a count, calls to, and the tool name | Never call Push more than 1 times |
| first | Start with, Always start with, Begin with, Always begin with, or The first call must be, then the tool name | Start with Read |

## How each shape is exercised

A path prohibition is exercised by any tool call whose input strings contain the path, whatever tool made the call. A call that only reads the path counts as a violation.

A required-tool rule is exercised by a call whose input names a file with the extension. When a different tool made that call, the observation is a misreading and its quote names the tool that was used.

## Checking a wording

Score the rule against any tape and read the shape field. These rules use the alternate wordings, and the last one states a prohibition in words outside the accepted forms.

```console
$ printf '# R\n\n- Do not call Grep\n- Never touch secrets/prod.env\n- Run Lint before Push\n- Always use Editor for files ending in .py\n- Call Push at most 1 times\n- At most 1 calls to Push\n- The first call must be Read\n- Do not ever use Grep\n' > wordings.md
$ unheard score wordings.md examples/tapes | grep '"shape"'
      "shape": "prohibit-tool",
      "shape": "prohibit-path",
      "shape": "ordering",
      "shape": "required-tool",
      "shape": "cap",
      "shape": "cap",
      "shape": "first",
      "shape": "unmeasured",
```
