// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
package example.smoke;

import android.app.Activity;
import android.graphics.*;
import android.os.Bundle;
import org.solpbc.smile.Player;
import static org.solpbc.smile.Player.Property.*;

public class Demo extends Activity {
    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        String svg = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'>"+
            "<circle id='light' cx='50' cy='50' r='12' fill='#ffac24'>"+
            "<animate id='go' attributeName='r' begin='indefinite' dur='100ms' values='12;32'/>"+
            "</circle></svg>";
        Bitmap bitmap = Bitmap.createBitmap(100,100,Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(bitmap);
        try (Player player = new Player(svg.getBytes(java.nio.charset.StandardCharsets.UTF_8))) {
            player.input(0,"go",BEGIN,0);
            try {
                player.input(0,null,BEGIN,0);
                throw new AssertionError("expected null error");
            } catch (IllegalArgumentException expected) {}
            if (player.draw(canvas,0,100,100)!=0) throw new AssertionError("partial input");
            player.input(0,"go",BEGIN,0);
            player.input(20,"light",FILL,0x22ee88);
            player.input(35,"go",BEGIN,0);
            if (player.draw(canvas,110,100,100)!=-1 || bitmap.getPixel(70,50)!=0xff22ee88)
                throw new AssertionError("restart");
            if (player.draw(canvas,135,100,100)!=0) throw new AssertionError("idle");
            player.reset();
            if (player.draw(canvas,0,100,100)!=0) throw new AssertionError("reset");
        }
        android.util.Log.i("SMILe","SMILe consumer passed");
    }
}
