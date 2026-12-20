// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
package example.smoke;

import static org.solpbc.smile.Player.Property.*;

import android.app.Activity;
import android.graphics.*;
import android.os.Bundle;
import org.solpbc.smile.Player;

public class Demo extends Activity {
  @Override
  public void onCreate(Bundle state) {
    super.onCreate(state);
    String svg = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'>"
        + "<circle id='light' cx='50' cy='50' r='12' fill='#ffac24'>"
        + "<animate id='go' attributeName='r' begin='indefinite' dur='100ms' values='12;32'/>"
        + "</circle><text id='note' y='14'>start</text></svg>";
    Bitmap bitmap = Bitmap.createBitmap(100, 100, Bitmap.Config.ARGB_8888);
    Canvas canvas = new Canvas(bitmap);
    try (Player player = new Player(svg.getBytes(java.nio.charset.StandardCharsets.UTF_8))) {
      player.setText("note", "夜 & day");
      try {
        player.setText("note", "x\ny");
        throw new AssertionError("expected one line");
      } catch (IllegalArgumentException expected) {
      }
      player.input(0, "go", BEGIN, 0);
      try {
        player.input(0, null, BEGIN, 0);
        throw new AssertionError("expected null error");
      } catch (IllegalArgumentException expected) {
      }
      if (player.draw(canvas, 0, 100, 100) != 0)
        throw new AssertionError("partial input");
      player.input(0, "go", BEGIN, 0);
      player.input(20, "light", FILL, 0x22ee88);
      player.input(35, "go", BEGIN, 0);
      if (player.draw(canvas, 110, 100, 100) != -1 || bitmap.getPixel(70, 50) != 0xff22ee88)
        throw new AssertionError("restart");
      if (player.draw(canvas, 135, 100, 100) != 0)
        throw new AssertionError("idle");
      player.reset();
      if (player.draw(canvas, 0, 100, 100) != 0)
        throw new AssertionError("reset");
    }
    byte[] label = ("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'>"
        + "<text id='n' x='10' y='50' fill='white'>word</text></svg>")
        .getBytes(java.nio.charset.StandardCharsets.UTF_8);
    try (Player p = new Player(label)) {
      Bitmap clean = Bitmap.createBitmap(100, 100, Bitmap.Config.ARGB_8888);
      for (int step = 0; step < 3; step++) {
        if (step == 1) p.setText("n", "");
        if (step == 2) p.reset();
        bitmap.eraseColor(0);
        p.draw(canvas, 0, 100, 100);
        if (bitmap.sameAs(clean) != (step == 1)) throw new AssertionError("label cache");
      }
    }
    byte[] mixed = ("<svg xmlns='http://www.w3.org/2000/svg' width='100' height='100'>"
        + "<title>Δ</title><desc>Signal</desc><unknown/>"
        + "<circle cx='50' cy='50' r='20' fill='currentColor'/></svg>")
        .getBytes(java.nio.charset.StandardCharsets.UTF_8);
    try (Player ignored = new Player(mixed)) {
      throw new AssertionError("strict accepted unknown content");
    } catch (IllegalArgumentException expected) {
    }
    for (int rgb : new int[]{0xef3070, 0x11bb55}) {
      try (Player p = new Player(mixed, Player.LoadMode.LOOSE, rgb)) {
        if (!p.title.equals("Δ") || !p.description.equals("Signal")
            || !p.warnings.contains("unknown"))
          throw new AssertionError("missing import information");
        p.draw(canvas, 0, 100, 100);
        if (bitmap.getPixel(50, 50) != (0xff000000 | rgb))
          throw new AssertionError("theme");
      }
    }
    byte[] path = ("<svg xmlns='http://www.w3.org/2000/svg' width='100' height='100'>"
        + "<path fill='#31aafa' d='M30 10H44V28H30Z'>"
        + "<animate attributeName='d' to='M56 10H70V28H56Z' dur='1s' fill='freeze'/>"
        + "</path></svg>").getBytes(java.nio.charset.StandardCharsets.UTF_8);
    try (Player p = new Player(path); Player q = new Player(path)) {
      p.draw(canvas, 5000, 100, 100);
      if (bitmap.getPixel(64, 18) != 0xff31aafa)
        throw new AssertionError("stale geometry");
      try {
        p.draw(canvas, 0, 100, 100);
        throw new AssertionError("backward draw");
      } catch (IllegalArgumentException expected) {
      }
      bitmap.eraseColor(0);
      q.draw(canvas, 0, 100, 100);
      if (bitmap.getPixel(37, 18) != 0xff31aafa || bitmap.getPixel(64, 18) != 0)
        throw new AssertionError("path isolation");
      bitmap.eraseColor(0);
      p.reset();
      p.draw(canvas, 0, 100, 100);
      if (bitmap.getPixel(37, 18) != 0xff31aafa)
        throw new AssertionError("reset geometry");
    }
    int margin = Math.max(14, 32);
    int side = Player.squareSide(454, 454, margin, true);
    if (side * Math.sqrt(2) > 454 - 2 * margin ||
        (side + 1) * Math.sqrt(2) <= 454 - 2 * margin ||
        Player.squareSide(454, 454, 0, false) != 454)
      throw new AssertionError("square fit");
    android.util.Log.i("SMILe", "SMILe consumer passed");
  }
}
