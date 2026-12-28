---
description: "Fix phones, tablets, OBS, Stream Deck and MIDI devices that do not connect to Selah."
---

# Phones, OBS and buttons

## A phone cannot open the page

The page says **Selah cannot be reached**, or the browser finds nothing.

1. Is Selah open on the computer?
2. In **Settings**, **Screen**, is **Who can open Selah's pages** set to **Phones and tablets on the same Wi-Fi as well**, and saved?
3. Is the phone on the **same** network? Turn off mobile data for a moment. Do not use the guest Wi-Fi, which often keeps devices apart.
4. Does the computer block it?
   - **Windows:** search for **Allow an app through Windows Firewall** and allow Selah on private networks. Also check that the church's Wi-Fi is set as a **private** network.
   - **Mac:** System Settings, **Network**, **Firewall**, **Options**. Allow incoming connections for Selah.
   - **Linux:** allow port 7070 in your firewall.
5. Has the address changed? Routers sometimes give a computer a new one. Press **Show code** again and scan it.
6. Turn off any VPN on the phone and the computer.

::: tip Same address every week
Ask whoever looks after the router to reserve an address for the computer. Then saved links keep working.
:::

## The code is not right

1. Look at the code in **Settings**, **Screen**, at the end of **Phones, tablets and OBS**.
2. After **Make a new code**, old links stop working. Scan again.
3. After ten wrong tries the page says **Too many wrong codes**. Wait one minute.

## The page says the connection was lost

It tries again by itself. If it happens often, the Wi-Fi is weak there. Connect the computer to the router with a cable, or move the tablet closer.

## The pages cannot be turned on

Settings shows the reason under the choice. Usually other programs are using all the ports from 7070 to 7079. Restart the computer, and open Selah first.

## OBS shows nothing

1. Is a song or verse on the screen now? The page is empty when the screen is black, cleared or on the logo, and for pictures and videos.
2. Copy the address again from Settings and paste it into the browser source.
3. Set the size to 1920 by 1080.
4. Press **Refresh cache of current page** in the source's properties.
5. Is the source above the camera in the list?
6. On another computer, the address must not begin with `localhost`. Choose **Phones and tablets on the same Wi-Fi as well**, save, and copy it again.

## A Stream Deck button does nothing

1. Is **Who can open Selah's pages** at least **Programs on this computer, such as OBS**?
2. Copy the address again. It has the code in it, and a new code ends the old address.
3. Open the address in a browser. If the slide changes, the address is right, so check the button: it needs the **Website** action with **GET request in background** on.

## A MIDI pedal does nothing

1. Is **Change slides with a MIDI device** on, and saved?
2. Press **Teach**, then the pedal. If nothing is noticed, the computer may not see it. Try another cable or USB port.
3. On Windows, only one program can often use a MIDI device. Close your music program and wait a few seconds.
4. Some pedals send keyboard keys, not MIDI. Set them to <kbd>Page Down</kbd> and <kbd>Page Up</kbd>, and they work without Teach.

## A clicker does nothing

Click on the Live page first. Clickers work like a keyboard and reach only the window in front.
