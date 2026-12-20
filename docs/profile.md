# Small screen profile 1

Use [SVG animation](https://www.w3.org/TR/SVG11/animate.html) with the restrictions below. The checker rejects unsupported elements and attributes. Use unitless coordinates and explicit presentation attributes.

## Drawing

Use a single `svg` in the SVG namespace with a required `viewBox`. Width and height in the viewBox must be at least 1. The player centres the drawing with uniform meet scaling. The host clips to its viewport. Elements can have unique IDs of 1 to 63 ASCII letters, digits, underscores or hyphens.

| Element | Attributes and defaults |
| --- | --- |
| g | One optional transform per group. Use rotate with an optional pivot, translate or scale with one or two arguments, or a six-number matrix. Nest groups to compose transforms. |
| circle, ellipse | cx and cy default to zero. Supply r for a circle or rx and ry for an ellipse. |
| rect | x and y default to zero. Supply width and height. Optional rx rounds all four corners with the same radius, clamped to half the corresponding dimension. |
| line | x1, y1, x2 and y2 default to zero. |
| polygon, polyline | Supply points with 2 to 1024 coordinate pairs. |
| path | Supply d. Absolute and relative M L H V C S Q T A Z commands become reusable paths. The parser approximates arcs with cubic curves. Use up to 1024 commands per path, with no consecutive closes. Keep arc radii between 0.01 and 8192, including the upper bound after radius correction. |

Groups and marks inherit fill (black), stroke (none), fill-opacity and stroke-opacity (1), stroke-width (1), stroke-linecap (butt, round or square), stroke-linejoin (miter, round or bevel), stroke-miterlimit (4), fill-rule (nonzero or evenodd), stroke-dasharray (none or one dash and gap of at least 1 each) and stroke-dashoffset (0). The first choice is the default. Use #rrggbb sRGB or none. Use separate paint opacities. Group opacity would need an offscreen layer to preserve overlaps.

## Time

Put animations directly inside the target. One animation can write each property. A track replaces the base value while active. Supply attributeName and a positive dur. Use whole milliseconds or decimal seconds with millisecond precision, up to one day. begin defaults to zero and accepts a positive or negative offset or indefinite with an ID. A negative offset starts partway through playback. repeatCount defaults to 1 and accepts an integer through 1000000 or indefinite. At an interior boundary the next pass starts at zero. At the end, fill defaults to remove and restores the base. freeze keeps the last value.

- animate accepts 2 to 64 semicolon-separated values or a from and to pair. Animate r, cx, cy, rx and ry on their corresponding round shapes, or x, y, width and height on rect. All marks can animate fill and stroke between solid colours, both paint opacities, stroke-width and stroke-dashoffset.
- animateTransform replaces the transform of a group. Use attributeName="transform" and type rotate, scale or translate with the same value lists. Write just the numbers in each value.
- set takes to for a supported mark property and holds it for the interval.

calcMode defaults to linear. discrete switches at each key time. spline requires one set of four keySplines numbers in [0,1] per interval. Separate sets with semicolons. Optional keyTimes must match the values and increase strictly from zero to one. A discrete list can end earlier. Without keyTimes, discrete assigns each value an equal interval. Other modes space the values evenly between the endpoints.

Start an indefinite track with Begin. restart defaults to always. whenNotActive ignores a new start during a run. never accepts just the first start. Rotate changes the angle of a group with an authored rotation, keeping the pivot. FillOpacity and StrokeOpacity change a mark. A property with a track cannot accept base changes.

Send ordered events from the last sample through the requested millisecond. Ties run in input order. A bad batch leaves the pose and clock unchanged. Reset and replay the original inputs to seek backwards. Each player keeps its own clock and latest inputs. Wake reports continuous motion, a future change time or idle until input.

## Limits

The reader accepts up to 65536 UTF-8 bytes and 2048 XML nodes. Keep to 12 levels below the root, 256 drawing nodes, 128 tracks and 64 inputs per call. Path storage allows 4096 floats per path and 16384 overall. Coordinates and authored angles have magnitude at most 8192. Radii and dimensions are nonnegative. Scale factors have magnitude at most 8 and matrix linear coefficients at most 4. Stroke width ranges from 0 to 256, miter limit from 1 to 64 and opacity from 0 to 1. The host supplies a positive viewport up to 8192 per side, angles within ±36000 degrees and document time from 0 to 10¹² ms.

The profile leaves out text, images, CSS, scripts, DTDs, external resources, use, gradients, filters, masks and clipping paths to keep loading and drawing bounded. Path morphing, motion paths, additive tracks and timing dependencies fall outside the single-writer model. Convert artwork to solid paths and put independent transforms on nested groups.

## Native frame

Use [smile.h](../smile.h) with one live handle per player on a single thread. Check the error string after opening. Free the handle even on a failed load. Queue changes, then draw. On error read the diagnostic and resend the whole batch. Read the frame before the next call. Keep the handle alive while using any borrowed span.

Index −1 returns the frame in document order. Each row contains 24 native floats. Slots 0 through 5 are the SVG affine matrix. Slot 6 selects group (0), circle (1), path (2), ellipse (3) or rect (4). Slots 7 through 10 hold centre and radii or origin and size. Slots 11 through 15 hold fill RGB, fill alpha, stroke RGB, stroke alpha and width. RGB is a packed integer with −1 for none. Slots 16 through 18 select cap, join and rule in the order listed above, starting at zero. Slots 19 through 23 hold dash, gap, offset, miter limit and corner radius.

Use a path row's zero-based index to read its geometry once. Opcodes 0 through 4 precede move, line, cubic, quadratic and close with 2, 2, 6, 4 and 0 coordinates respectively.
