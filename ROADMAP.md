# A drawing you can use

**Design proposal.** SMILe can already [play SVG](docs/profile.md) and [compile compact scenes](SMILE.md). The controls, bindings and widget hosts below are ideas for a future experiment. The examples use proposed syntax. There’s no release date or new file format yet.

Imagine a garden where each flower represents a task. Tap a bud to finish the task and it opens. VoiceOver reads “Morning walk, completed.” On a watch with two buttons, move between flowers and press select. When the app opens again, the right flowers are still in bloom.

The artist draws how a flower opens. The host knows what completing a task means. **Can one drawing describe enough of the interaction for each device to offer a familiar control?**

## Let a value choose the frame

Try [Sunrise in the playground](https://solpbc.github.io/SMILe/#garmin). Today the sun moves with time. Now imagine a version where it rises a little each time you finish a glass of water.

Give the sun a one-second animation from y = 138 to y = 38. Map the count to a point on that timeline. At three glasses out of four, sample the drawing at 750 ms. Undo one glass and sample it at 500 ms.

| Glasses | 0 | 1 | 2 | 3 | 4 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sample time (ms) | 0 | 250 | 500 | 750 | 1000 |
| Sun position (y) | 138 | 113 | 88 | 63 | 38 |

The artist can change the path from one value to the next by adding a keyframe. The app still counts glasses. On a richer display the same count might also change the color of the sky.

We tried the arithmetic with the [version 1 reader](src/compact.rs). A 66-byte test scene held two circles, each with one manual track. At a fixed sample time of 1000 ms, starting the sun’s track at 250 ms selected its 75% pose. A separate trigger set the other circle’s radius to 0 or 9. Reconstructing the triggers from the values worked in either direction. This exercised the sampler alone. The host supplied the values and trigger times.

## What an author might write

This sketch adds a namespace to SVG. The proposed compiler would read the extra declarations before passing the artwork to the SVG player. The current compiler rejects them.

```xml
<svg xmlns="http://www.w3.org/2000/svg"
     xmlns:s="urn:smile:proposal" viewBox="0 0 200 200">
  <s:state>
    <s:number id="glasses" min="0" max="4" initial="0"/>
  </s:state>

  <circle cx="100" cy="138" r="18" fill="#ffb750">
    <animate id="s" attributeName="cy" values="138;38"
             begin="indefinite" dur="1s" fill="freeze"
             s:progress="glasses"/>
  </circle>

  <s:column>
    <s:artwork/>
    <s:label value="glasses" format="{value} of 4"/>
    <s:button label="Add a glass">
      <s:increment target="glasses"/>
    </s:button>
  </s:column>
</svg>
```

A companion file could carry the same declarations if drawing tools strip unfamiliar markup. Test both approaches by editing the picture in an ordinary SVG editor and opening it again.

## Compile two trees that share state

The **drawing tree** describes shapes, paint and animation. The **interface tree** describes layout, labels, controls and their actions. A binding connects a named value to a drawing track or a native view. The host maps each interface node to a control it already knows how to build.

| Where the control lives | What the artist specifies | What the host supplies |
| --- | --- | --- |
| Beside the drawing | A column with a picture, a count and a button | Text that can grow and reflow, plus a native button |
| Over the drawing | A labeled region anchored to a fixed part of the picture | A tap target and keyboard focus in the right place |
| As part of the drawing | A flower group with a toggle role and a stable ID | A native toggle with the flower as its visual appearance |

For the flower, give the closed bud and the open bloom the same generous target. A moving petal shouldn’t move the button out from under a finger. If the targets overlap on a small screen, offer a labeled list.

Start with rows, columns, overlays, artwork, labels, dates, buttons and toggles. Give values explicit types and bounds. Keep the action set small enough to inspect in full, starting with set, increment, decrement, toggle and reset. Let the host decide which actions it accepts. A drawing can request an action. It gets no scripts, network access or arbitrary calls into the app.

### Follow one press

1. The native button sends the host a control ID and the action for this widget instance.
2. The host checks the action, updates the count within its bounds and saves it separately from the artwork.
3. Both trees read the same saved value. The label changes to “3 of 4” and the sun moves to y = 63.
4. A live view may animate the movement. A snapshot can show the final pose immediately. With motion reduced, the count and picture still agree.

Stable IDs let an art update preserve progress. Two copies of a widget should keep independent state unless the person using them chooses to share it.

## Choose playback for the surface

| Surface | First approach to test |
| --- | --- |
| App or web page | Draw live frames and use SwiftUI or HTML controls. Let a slider scrub a bound value. |
| Home Screen widget | Use native buttons and toggles. Save the result in an App Intent, then draw the new pose when the timeline reloads. |
| Clock or countdown | Schedule meaningful changes ahead of time. Let the system keep a native timer label current between them. |
| Small watch | Compile a reduced drawing and map the essential actions to physical buttons. Report what was omitted. |
| Static preview | Pick a representative pose and a readable label. Hide controls that cannot respond. |

Apple’s [Canvas](https://developer.apple.com/documentation/swiftui/canvas) gives individual marks no built-in controls or accessibility. Test [native widget interaction](https://developer.apple.com/documentation/widgetkit/adding-interactivity-to-widgets-and-live-activities), [live dates](https://developer.apple.com/documentation/widgetkit/displaying-dynamic-dates) and [short update animations](https://developer.apple.com/documentation/widgetkit/animating-data-updates-in-widgets-and-live-activities) separately. Verify the result on a device with large text, VoiceOver, tinting, privacy redaction and Reduce Motion.

Keep [compact v1](SMILE.md#version-1-layout) readable. Try an ordinary scene plus a separate interface description first. If they need to travel together, explore a versioned container with optional sections for layout, state declarations, bindings, actions, strings and fallback artwork. An older reader must be able to reject an unsupported package safely.

## Three experiments, in order

1. **Sunrise.** Build one counter in the playground and a small SwiftUI app. Compare the five poses above, undo, relaunch and try two independent instances. Then try the same action in a WidgetKit extension with the app closed.
2. **Garden.** Give each flower its own toggle. Test overlapping blooms, keyboard and screen reader navigation, an artwork update and a one-bit screen with buttons. Can someone finish every task without relying on color?
3. **Hourglass.** Start, pause and reset a timer. Compare a live animation with scheduled snapshots and a system timer label. Check that reopening after the deadline gives the correct result even if no intermediate frame ran.

Along the way, give the playground a state inspector, a simulated clock and a view of the controls in focus order. Let authors preview each target and see which features survive, which need alternatives and which prevent export.

The first milestone is small. Press a real button, close the app, open it again and find the sun exactly where you left it.
