---
description: "Show song words and Bible verses over your live stream with OBS or vMix."
---

# OBS, vMix and streaming

Selah gives your streaming program the words of the service with nothing behind them, ready to lay over the picture from your camera.

![How the words look over a picture](/screens/lower.webp)

## Streaming on the same computer

1. In Selah, open **Settings**, **Screen**, **Phones, tablets and OBS**.
2. Choose **Programs on this computer, such as OBS** and press **Save settings**.
3. Beside **Words for OBS or vMix**, press **Copy**.
4. In OBS, press **+** under Sources and choose **Browser**.
5. Paste the address. Set the width to **1920** and the height to **1080**.
6. Move the source above your camera in the list.

In vMix, add a **Web Browser** input with the same address and size, and use it as an overlay.

The words now follow the service. When the screen is black, cleared or on the logo, the stream shows no words.

## Streaming on another computer

Choose **Phones and tablets on the same Wi-Fi as well** instead. The address then works on other computers in your network.

## Other things to add

| Page | Use on the stream |
| --- | --- |
| **The screen** | A full picture of what the congregation sees, for a scene without the camera. It has no sound. |
| **Captions** | What is being said, while Selah is listening |

## With a video mixer

If your mixer takes HDMI and can remove green:

1. Connect one of the computer's outputs to the mixer.
2. Under **Also use** for that screen, choose **Words over green, for a video mixer**.
3. On the mixer, set the key to green.

## No projector

If the words go only to the stream, choose **None — I only use OBS, vMix or tablets** under **Which screen**.

## NDI

Selah does not send NDI itself. If you need it, let OBS show Selah's page and send that on with an NDI plugin for OBS.

## Good to know

- If you press **Make a new code**, copy the address into OBS again.
- Selah must be open before OBS can show the page.
- Check that your licence covers song words on a stream. Showing them in the building and streaming them are often two different permissions.
