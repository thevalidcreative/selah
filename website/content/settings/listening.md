---
description: "Suggestions for quoted verses, changing slides by voice, and using your own voice model."
---

# Listening

What Selah does with the words it hears after you press **Listen** on the Live page.

![The Listening tab](/screens/set-listening.webp)

## Suggest verses that are only quoted

**On** to begin with. Selah suggests a verse when it knows the words, even if nobody says where it is. Turn it off if you only want verses that are named.

## Change slides by voice

**Off** to begin with. When it is on, these change the slide if they are said as a sentence of their own:

- **Forward:** "next slide", "next verse", "go to the next slide"
- **Back:** "previous slide", "last slide", "previous verse", "go back a slide"

"Please" is allowed. In the middle of a longer sentence they do nothing.

## Your own voice model

Leave this empty to use the model that comes with Selah. To use another Moonshine model, type the path of its folder. The folder must hold an encoder and a decoder (`encoder_model….onnx` and `decoder_model….onnx`) and a `tokenizer….json`. If it cannot be used, Selah goes back to its own.
