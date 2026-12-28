---
description: "How Selah recognises Bible verses in speech, and what it can and cannot understand."
---

# Verse detection

While it is listening, Selah looks for two things: verses that are **named** and verses that are **quoted**. This page explains what it understands, so that you know what to expect. To use it, see [Let Selah listen for verses](/guides/listening).

## Named verses

It needs a book of the Bible followed by a chapter. A verse is optional.

| Said | Suggested |
| --- | --- |
| "John chapter three, verse sixteen" | John 3:16 |
| "Romans eight, verse twenty-eight" | Romans 8:28 |
| "First Corinthians thirteen, verses four to seven" | 1 Corinthians 13:4-7 |
| "the twenty-third Psalm" | Psalms 23 |
| "John and Mary came to church" | Nothing |
| "chapter three was difficult" | Nothing |

A place that does not exist, such as John 45, is never suggested.

If someone says "John chapter three" and, after a pause, "verse sixteen", Selah listens to both parts together. The pause can be about eight seconds.

## Quoted verses

If no verse is named, Selah compares the words with every Bible you have installed. A few wrong or missing words do not matter. It stays quiet when:

- the quote is very short, or made of very common words. At least three telling words must match.
- the same words are in many places in the Bible
- the verse already came up in the last ten minutes

## What it does with a match

It shows a card. It never puts a verse on the screen by itself, and never invents one.

## What it cannot do

- Understand languages other than English.
- Tell people apart. Whoever is loudest in the microphone is heard.
- Hear through loud music.
- Follow references without a book, such as "and in verse eighteen", unless they come straight after the book and chapter.

## Voice model

Selah comes with a small speech model called Moonshine, which runs on the computer's normal processor. If you have another Moonshine model, you can point to its folder under [Settings, Listening](/settings/listening#your-own-voice-model). Most people never need this.
