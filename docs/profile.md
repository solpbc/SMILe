# Small screen profile 3

Use [SVG animation](https://www.w3.org/TR/SVG11/animate.html) with the restrictions below. Strict loading rejects unsupported elements and attributes. [Loose loading](embed.md#import-options) first tries the strict profile. If that fails it can ignore unknown presentation properties, use a generic font, flatten text, keep a base pose or omit an unsupported element, animation or filter. Unsupported masks and clips can cost the whole affected subtree. Inspect the import warnings. A document can still fail, including for malformed XML, unsafe resources, invalid geometry or exhausted budgets. Neither mode runs code or loads linked files. Coordinates are unitless. Prefer presentation attributes for portable artwork.

## Drawing

Use a single `svg` in the SVG namespace with a `viewBox`. With no viewBox, provide both width and height as numbers or px lengths. The [importer](../art/export.svg) uses them as a box at the origin. An explicit viewBox wins over numeric dimensions. Loose mode can use it in place of physical or percentage dimensions. The root can supply inherited paint, color, font properties and one plain title and description of up to 2048 bytes each. Width and height in the viewBox must be at least 1. The default is centred uniform meet scaling. Set preserveAspectRatio to none or one of the nine alignments with meet or slice. The host clips to its viewport. Elements can have unique IDs of 1 to 63 ASCII letters, digits, underscores or hyphens.

| Element | Attributes and defaults |
| --- | --- |
| g | Use up to eight transforms on a group or shape. Combine rotate with an optional pivot, translate or scale with one or two arguments, skewX or skewY up to ±80°, and six-number matrices. |
| circle, ellipse | cx and cy default to zero. An omitted r starts at zero. Supply rx and ry for an ellipse. |
| rect | x and y default to zero. Supply width and height. Optional rx rounds all four corners with the same radius, clamped to half the corresponding dimension. |
| line | x1, y1, x2 and y2 default to zero. |
| polygon, polyline | Supply points with 2 to 1024 coordinate pairs. |
| path | Supply d. Absolute and relative M L H V C S Q T A Z commands become reusable paths. The parser approximates arcs with cubic curves. Use up to 1024 commands per path, with no consecutive closes. Keep arc radii between 0.01 and 8192, including the upper bound after radius correction. |

Groups and marks inherit fill (black), stroke (none), fill-opacity and stroke-opacity (1), stroke-width (1), stroke-linecap (butt, round or square), stroke-linejoin (miter, round or bevel), stroke-miterlimit (4), fill-rule (nonzero or evenodd), stroke-dasharray (none, a single length of at least 1 repeated for the gap, or two nonnegative lengths totaling at least 1) and stroke-dashoffset (0). The first choice is the default. Use solid sRGB colors such as #rrggbb, #rgb and named colors, or none. The host supplies the initial color for `currentColor`. A group with opacity below one composites its children together before fading. See [overlapping circles](../art/opacity.svg).

## Reuse and layout

Put reusable geometry directly inside a root defs block. A [use](../art/use.svg) takes a local href beginning with # and optional x and y offsets. A [symbol](../art/symbol.svg) requires a viewBox and takes its width and height from the use. It clips at the instance edges and honors preserveAspectRatio. Geometry definitions contain static vector marks and groups. Keep use outside definitions. Give a use element an ID to change its opacity. For a copy without a symbol viewport, you can also change its scale and translation. The x and y offsets stay inside the transform. IDs inside copied geometry remain private.

## Paint and effects

The native canvases draw solid geometry, paths, text and live gradients. Complex paint compiles once with [resvg](https://github.com/linebender/resvg) to a transparent bitmap. The compiler can move a rigid transform or fade onto a group outside the cached paint. Put other live geometry in separate elements. The [moving gradient](../art/layered.svg) shows this arrangement. Bitmap contents have no live IDs. Large zoom factors can soften their edges.

| Feature | Accepted form |
| --- | --- |
| [Linear](../art/linear.svg) and [radial](../art/radial.svg) gradient | Use fill or stroke with url(#id). Set gradientUnits to objectBoundingBox or userSpaceOnUse. Use pad, reflect or repeat. Set x1, y1, x2, y2 or cx, cy, r, fx, fy. A fixed invertible gradientTransform can use up to eight transforms. Each stop needs offset and stop-color. Optional stop-opacity fades it. |
| [Pattern](../art/pattern.svg) | Set patternUnits to userSpaceOnUse. Supply width and height between 1/400 and one full viewBox dimension. Optional x and y shift the tile. Use solid shapes inside it. |
| [Blend](../art/blend.svg) | Put style="isolation:isolate" on a static group. Set mix-blend-mode in a child shape's style to multiply, screen, overlay, darken, lighten, difference or exclusion. |
| [Clip](../art/clip.svg) and [mask](../art/mask.svg) | Reference clipPath or mask by local URL. Use direct shapes in user coordinates. Masks use luminance by default or mask-type="alpha". Mask shapes can reference gradients. |
| [Filter](../art/eclipse.svg) | Chain up to four feGaussianBlur, feOffset or feColorMatrix primitives with default regions. Use sequential inputs, SourceGraphic, SourceAlpha or an earlier named result as in [this filter](../art/filter-input.svg). Use a single stdDeviation up to 5% of the shorter viewBox side, dx and dy, or a 20-number matrix with coefficients within ±8. Optional color-interpolation-filters accepts linearRGB or sRGB. |

Define resources directly in defs with unique IDs. Use 1 to 32 children per gradient, tile, mask or clip. A layer contains a single shape or grouped shapes, at most 64 elements including the group. Four marks per layer can carry effects. Use fill, stroke, stroke-width, fill-rule and opacities on these shapes. Static layers also accept line caps and joins. Keep dashes and changing geometry on live vectors. A [shape fade](../art/mark-fade.svg) composites its fill and stroke together. A fully transparent cached layer fails loading.

### Live gradients

Use a pad gradient with 2 to 32 stops, no gradientTransform and no separate focal point. Give each mark its own fill or stroke reference. These forms draw directly on the canvas.

- With gradientUnits="userSpaceOnUse", give numeric coordinates for a [linear gradient on a moving path](../art/curtain.svg) or a radial gradient on any vector mark. Set both endpoints or the centre and radius.
- With the default objectBoundingBox units, use either gradient on a [circle](../art/halo.svg), or a vertical or horizontal linear gradient on a rectangle or ellipse. The gradient follows the mark as it moves and grows.
- Inside a stop, animate stop-color or stop-opacity with animate or set. Keep offset fixed. For host control, name the stop and send Fill or FillOpacity. Send Fill to the gradient ID to recolor every stop in one operation while retaining their opacities. This requires that no stop has a color animation. All [copies](../art/lanterns.svg) share the change. Use fill-opacity on a single shape to change just that one.

A live gradient takes one row plus one per stop, shared by all marks. It uses no bitmap slots. The watch adapters sample extra colors between stops to approximate SVG interpolation through transparency. Put filters, masks and static paint in separate layers. Animated stops cannot be baked into a bitmap.

### Moving cutouts

- A [clip](../art/cutout.svg) can animate one rectangular or circular opening. Zero width, height or radius hides everything inside. For an [opaque white mask](../art/iris.svg), specify maskUnits="userSpaceOnUse" and a numeric region. Put other effects on a separate group.
- A [black and white stencil](../art/stencil.svg) can reveal a solid rectangle covering the viewBox. Use default mask units, at most 64 elements per stencil and up to four stencils. Draw white to add the rectangle’s ink and black to erase from its isolated layer. Separate ink and erasure into different groups when fading. Use clocked shapes without IDs inside the mask. This keeps the animated paths on the native canvas. General animated grayscale masks remain outside this profile.

## Text, images and inline styles

[Text](../art/text.svg) uses a single line of 1 to 128 characters with collapsed whitespace. x and y position its baseline. Choose start, middle or end for text-anchor. Use serif, sans-serif or monospace with font-size between 1 and 256, optionally in px. The defaults are serif and 16. Use normal, bold, 400 or 700 for font-weight and normal or italic for font-style. Set fill and fill-opacity on text or inherit them from a parent. Font settings inherit through groups. A font list can supply a generic fallback. Use [separately positioned runs](../art/runs.svg) with an x and y on each tspan. Put the ID on a parent group. Each platform supplies its own glyphs and metrics. Convert lettering to paths for exact outlines.

[Images](../art/image.svg) take a base64 PNG data URL in href. Supply width and height, with optional x and y. The source can be up to 400 by 400 pixels. Use meet alignment or none. Animate text and images through a parent group.

[Inline styles](../art/inline.svg) accept fill, stroke, their opacities, stroke-width, stroke-linecap, stroke-linejoin, fill-rule, opacity, stop-color, stop-opacity and the text properties above where supported. The last inline declaration wins over a presentation attribute. Stylesheets, selectors, web fonts and external references are outside the profile.

## Time

Put animations directly inside the target. One animation can write each property. A track replaces the base value while active. Supply a positive dur. A set can omit dur to hold until stopped. Set attributeName on every animation except animateMotion. Use whole milliseconds or decimal seconds with millisecond precision, including unitless seconds, up to one day. begin defaults to zero and accepts a positive or negative offset or indefinite with an ID. A negative offset starts partway through playback. repeatCount accepts positive numbers up to 1000000 or indefinite. A [fractional count](../art/fraction.svg) must end on a whole millisecond. Without a count the animation plays once unless repeatDur specifies the total repeat interval. When both apply the earlier limit wins. An absolute end time needs a clock begin. max caps the active interval. min can extend the restart lock after playback ends. A frozen value holds during that extension. At an interior boundary the next pass starts at zero. At the end, fill defaults to remove and restores the base. freeze holds the sampled endpoint, including at a partial repeat.

- animate accepts 2 to 64 semicolon-separated values or a from and to pair. A values list takes precedence. For a single mark property, `to` can start from its known base. A host cannot change that same property while the scene owns the track. Animate r, cx, cy, rx and ry on their corresponding round shapes, or x, y, width and height on rect. Live vector marks can animate fill and stroke between solid colours, both paint opacities, stroke-width, stroke-dashoffset and [dash lengths](../art/dash-live.svg). For a [path morph](../art/morph.svg), supply d and matching normalized commands at each key. The player interpolates corresponding points. It cannot infer a correspondence between unrelated contours. Paced morphing is unsupported.
- animateTransform replaces the transform of a group or vector shape. Use attributeName="transform" and type rotate, scale, translate, skewX or skewY with the same value lists. Write just the numbers in each value.
- Animate opacity on a group. Use [animateMotion](../art/motion.svg) on an untransformed group or vector mark with one continuous path. The player flattens the curve at load with a 0.05-unit tolerance and stores up to 1024 points. Supply path data or an [mpath](../art/local-motion.svg) referencing a separate untransformed static path by local href or xlink:href. Motion uses paced interpolation. Rotate by a fixed angle, auto or auto-reverse.
- set takes to for a supported mark property and holds it for the interval.

For animate and animateTransform, calcMode defaults to linear. paced spaces distinct consecutive values by distance and omits keyTimes. Use it for numeric, color, scale or translate tracks. discrete switches at each key time. spline requires one set of four keySplines numbers in [0,1] per interval. Separate sets with semicolons. Optional keyTimes must match the values and increase strictly from zero to one. A discrete list can end earlier. Without keyTimes, discrete assigns each value an equal interval. Other modes space the values evenly between the endpoints.

A [linked start](../art/linked.svg) can follow one animation’s begin or end with a clock offset. A clock followed by a semicolon and a linked time can seed a periodic chain. Use a positive period up to one day, default restart, one writer per property and intervals that fit the period. Every dependency must advance or preserve time. For a manual trigger, use a direct link such as `begin="waveA.begin"` with an optional positive offset and no clock seed. Each accepted start, including a restart, starts the linked track after the specified delay. For example, [three lights](../art/echo.svg) follow one tap at 250 ms intervals. Each linked track can hold up to 64 future starts. An overflowing batch fails before anything changes. Stopping the trigger leaves that track running on its own schedule. Manual end links, chains from manual starts, overlapping periodic intervals and unseeded cycles are outside the profile.

Start an indefinite track with Begin. End stops a manual run. restart defaults to always. whenNotActive ignores a new start during a run. never accepts just the first start. Rotate replaces a single authored rotation and keeps its pivot. Scale replaces a group transform with a uniform scale. ScaleLocal keeps the translation and replaces the linear part with a uniform scale. TranslateX and TranslateY set its matrix offsets. Opacity changes a group. Fill and Stroke take packed RGB integers. FillOpacity, StrokeOpacity and StrokeWidth affect the corresponding paints. X and Y move a circle or ellipse centre or a rectangle origin. Radius changes a circle. Width and Height resize a rectangle. Text accepts X, Y, Fill and FillOpacity. See [label replacement](embed.md#replace-a-label). The [C enum](../smile.h) gives the event order used in fixture traces. A property with a track cannot accept base changes.

Send ordered events from the last sample through the requested millisecond. Ties run in input order. A bad batch leaves the pose and clock unchanged. Reset and replay the original inputs to seek backwards. Each player keeps its own clock and latest inputs. Wake reports continuous motion, a future change time or idle until input.

## Limits

The reader accepts up to 65536 UTF-8 bytes and 2048 XML nodes. Keep to 12 levels below the root, 384 drawing nodes, 128 tracks and 64 inputs per call. Path storage allows 4096 floats per path and 16384 overall. Morph keys have a separate shared allowance of 16384 floats. Import permits 64 warnings of up to 512 bytes each. Coordinates and authored angles have magnitude at most 8192. Radii and dimensions are nonnegative. Scale factors have magnitude at most 8 and matrix linear coefficients at most 4. Stroke width ranges from 0 to 256, miter limit from 1 to 64 and opacity from 0 to 1. The host supplies a positive viewport up to 8192 per side, angles within ±36000 degrees and document time from 0 to 10¹² ms.

Each scene allows four bitmaps including images. Paint layers use the local bounds of the art, including filter margins. Keep those bounds within twice the viewBox dimensions. Each layer is at most 400 by 400 pixels, or 640,000 bytes before the native canvas copy. The cumulative transform budget limits the product of linear magnitudes to 65536, allowing for future host changes.

The profile omits nested SVG documents, scripts, DTDs, linked resources, additive tracks and general timing graphs. Use groups for independent transforms and let the host translate app events into named inputs.

## Native frame

Use [smile.h](../smile.h) with one live handle per player on a single thread. Check the error string after opening. Free the handle even on a failed load. Queue changes, then draw. On error read the diagnostic and resend the whole batch. Read the frame before the next call. Keep the handle alive while using any borrowed span.

Index −1 returns the frame in document order. Each row contains 24 native floats. Slots 0 through 5 are the SVG affine matrix. Slot 6 selects group (0), circle (1), path (2), ellipse (3) rect (4), bitmap (5) or text (6). Circles use slots 7 through 9 for cx, cy and r. Ellipses use slots 7 through 10 for cx, cy, rx and ry. Rectangles use the same four slots for x, y, width and height. Slots 11 through 15 hold fill RGB, fill alpha, stroke RGB, stroke alpha and width. RGB is a packed integer with −1 for none. Slots 16 through 18 select cap, join and rule in the order listed above, starting at zero. Slots 19 through 23 hold dash, gap, offset, miter limit and corner radius.

Read a path by its zero-based row index. When slot 23 is one, read the current geometry after every draw with `smile_span` or Rust’s `Player::path`. `Scene::path` always returns base geometry. Cache other paths once. Opcodes 0 through 4 precede move, line, cubic, quadratic and close with 2, 2, 6, 4 and 0 coordinates respectively.

For group rows, slot 7 carries opacity and 23 holds the exclusive end row. Clip to a local box at the origin when slots 9 and 10 give positive dimensions. Compose the children together at group opacity. Child matrices already include all ancestors.

Rows 7 and 8 in the kind field start a rectangular or circular clip. Read geometry as for the corresponding mark. Kind 9 starts a rectangular clip and an isolated stencil layer. Inside that layer paint −2 means destination-out. Kind 10 composites a whole group with destination-out and the opacity in slot 7. Each of these containers ends at the exclusive index in slot 23.

For a bitmap, slots 7 through 10 give its destination rectangle. Slots 16 and 17 give pixel dimensions. Read premultiplied RGBA bytes from smile_pixels. For text, smile_text returns UTF-8 bytes. Slots 7 through 10 give x, baseline y, size and anchor index. Slots 16 through 18 give family index, bold and italic flags. Indices start at zero in the order listed above.

Paint values at or below −3 refer to a live gradient. Subtract the value from −3 to get the zero-based header index. Skip a kind 11 header and its kind 12 stops when drawing, resuming at the exclusive index in slot 23. Header slots 7 through 10 hold x1, y1, x2, y2 for linear or cx, cy, r, 0 for radial. Slot 16 is 1 for radial and 0 for linear. Slot 17 is 1 for bounding box fractions and 0 for local user units. Stop slots 7, 11 and 12 hold offset, RGB and opacity. Multiply stop opacity by the mark’s paint opacity.
