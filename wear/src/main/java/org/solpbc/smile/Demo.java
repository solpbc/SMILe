// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
package org.solpbc.smile;

import android.app.Activity;
import android.graphics.Canvas;
import android.os.*;
import android.view.View;
import java.io.*;
import java.util.Scanner;

public class Demo extends Activity {
    private Player player;
    private long fixed, origin;
    private boolean active, right;
    private View surface;
    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        String file=getIntent().getStringExtra("art");
        fixed=getIntent().getLongExtra("ms",-1);
        try (InputStream xml=getAssets().open((file==null?"gauge":file)+".svg");
             Scanner lines=new Scanner(getAssets().open("input.txt"))) {
            ByteArrayOutputStream bytes=new ByteArrayOutputStream();
            byte[] chunk=new byte[4096];
            int n;
            while ((n=xml.read(chunk))!=-1) bytes.write(chunk,0,n);
            player=new Player(bytes.toByteArray());
            while (lines.hasNextLong()) {
                long at=lines.nextLong();
                if (at>fixed) break;
                player.input(at,lines.next(),Player.Property.values()[lines.nextInt()],lines.nextFloat());
            }
        } catch(IOException e) { throw new IllegalStateException(e); }
        String bench=getIntent().getStringExtra("bench");
        player.rebuildPaths="rebuild".equals(bench);
        long[] samples=new long[180];
        long[] intervals=new long[179];
        long cpu=android.os.Process.getElapsedCpuTime();
        long bytes=Long.parseLong(Debug.getRuntimeStat("art.gc.bytes-allocated"));
        origin=SystemClock.uptimeMillis();
        surface=new View(this) {
            int frames;
            long prior;
            @Override protected void onDraw(Canvas c) {
                int s=Math.min(getWidth(),getHeight())*4/5;
                c.translate((getWidth()-s)/2,(getHeight()-s)/2);
                c.clipRect(0,0,s,s);
                long ms=fixed>=0?fixed:SystemClock.uptimeMillis()-origin;
                long start=System.nanoTime();
                boolean timing="cached".equals(bench) || "rebuild".equals(bench);
                long wake=player.draw(c,timing?frames*16L:ms,s,s);
                if (bench!=null) {
                    if ("probe".equals(bench)) {
                        android.util.Log.i("SMILe","ms="+ms+" wake="+wake);
                    } else {
                        if (frames>=samples.length) return;
                        samples[frames]=System.nanoTime()-start;
                        if (frames>0) intervals[frames-1]=start-prior;
                        prior=start;
                        frames++;
                        if (frames==samples.length) {
                            long used=Long.parseLong(Debug.getRuntimeStat("art.gc.bytes-allocated"))-bytes;
                            long cost=android.os.Process.getElapsedCpuTime()-cpu;
                            java.util.Arrays.sort(samples);
                            java.util.Arrays.sort(intervals);
                            android.util.Log.i("SMILe",bench+" hw="+c.isHardwareAccelerated()+" frames="+frames+
                                " elapsed_ms="+ms+" cpu_ms="+cost+" p95_ns="+samples[170]+
                                " p99_ns="+samples[178]+" interval95_ns="+intervals[170]+" managed_bytes="+used+" pss_kib="+Debug.getPss());
                            return;
                        }
                    }
                }
                if (active && fixed<0) {
                    if (wake==-1) postInvalidateOnAnimation();
                    if (wake>ms) postInvalidateDelayed(wake-ms);
                }
            }
        };
        surface.setOnClickListener(v->{
            if (fixed>=0) return;
            long now=SystemClock.uptimeMillis()-origin;
            if ("probe".equals(bench)) android.util.Log.i("SMILe","tap="+now);
            right=!right;
            player.input(now,"hand",Player.Property.ROTATE,right?37:-55);
            player.input(now,"ping",Player.Property.BEGIN,0);
            v.invalidate();
        });
        surface.setBackgroundColor(0xff000000);
        setContentView(surface);
        if ("probe".equals(bench)) {
            for (int delay:new int[]{500,570,1500})
                surface.postDelayed(surface::performClick,delay);
        }
    }
    @Override protected void onResume(){super.onResume();active=true;surface.invalidate();}
    @Override protected void onPause(){active=false;super.onPause();}
    @Override protected void onDestroy(){player.close();super.onDestroy();}
}
