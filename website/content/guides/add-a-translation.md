---
description: "Add another Bible translation to Selah, verse by verse or a chapter at a time."
---

# Add a Bible translation

WEB, KJV and ASV come with Selah. You can add others, but Selah does not download their words: most modern translations are under copyright, so you add the text you are allowed to use.

![The Add a Translation tab](/screens/bible-add.webp)

## 1. Create the translation

Open **Bible**, then **Add a Translation**.

- **If it is in the list** (NKJV, NIV, ESV, NLT, NASB, CSB, MSG, AMP and others), press **Add**. This makes an empty translation with the right name.
- **If it is not,** use **A translation Selah does not list** and give it a short id, a name and a short name.

## 2. Add verses

Choose the translation, book and chapter first. Then use either way.

### One verse

Type only the words of the verse, without its number or quotation marks, and press **Save this verse**. A verse can have up to 400 characters here.

### A whole chapter

1. Under **Paste a whole chapter**, press **Copy the prompt**.
2. Paste the prompt into an AI chat that you use, together with the chapter's text from your own copy.
3. Copy its answer and paste it into Selah.
4. Read what Selah found, then save.

The prompt asks for the chapter as a list in this shape. You can also write it yourself:

```json
[
  {
    "book": "John",
    "chapter": 11,
    "verse": 35,
    "text": "Jesus wept."
  }
]
```

Selah checks the list before saving. It refuses more than one chapter at a time, repeated verse numbers, empty verses and extra fields, and says which line is wrong.

::: warning Compare it with your Bible
An AI chat can change words or make up verses. Read the chapter against your printed or licensed text before you show it in church.
:::

## Rename or remove a translation

Both are on the same tab. Removing a translation removes its verses as well. WEB, KJV and ASV cannot be renamed or removed.

## Permission

Publishers set rules for showing their text in church. Many allow a certain number of verses if you name the translation, and Selah puts the short name on the slide. Check the publisher's rules for the version you use.

## If a verse is missing

If a verse was never added, Selah says so instead of showing another version. Add the verse, or choose a Bible that has it.
