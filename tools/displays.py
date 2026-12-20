# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Capture the five real playground canvases for the README."""

import os
from pathlib import Path
from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM"))
    page = browser.new_page(
        viewport={"width": 1330, "height": 900},
        device_scale_factor=1.5,
        reduced_motion="reduce",
    )
    page.goto(Path("playground.html").resolve().as_uri() + "#garmin")
    page.wait_for_selector("#pack:enabled")
    page.evaluate("""()=>{
      const strip=document.createElement('div')
      strip.id="strip"
      document.body.append(strip)
    }""")
    for device in ["fr970", "venux1", "solar", "fr55", "instinct2"]:
        page.select_option("#device", device)
        page.evaluate("""()=>{
          const el = id=>document.getElementById(id)
          const frame = el("case").cloneNode(true)
          const canvas=frame.querySelector("canvas")
          canvas.getContext("2d").drawImage(el("screen"),0,0)
          frame.removeAttribute('id')
          frame.removeAttribute("style")
          canvas.removeAttribute('id')
          const card=document.createElement("div")
          const name=document.createElement("strong")
          const desc=document.createElement("span")
          name.textContent=el("device").selectedOptions[0].text
          desc.textContent=el("spec").textContent.split(" · ").slice(0,2).join(" · ")
          card.append(frame,name,desc)
          el("strip").append(card)
        }""")
    page.add_style_tag(
        content="""
      #strip { display:flex;justify-content:space-evenly;align-items:center;
        padding:35px 10px 26px;background:linear-gradient(120deg,#1a2835,#0b1014); }
      #strip>div {display:grid;justify-items:center;width:250px}
      #strip>div>div {position:relative;width:202px;height:202px;overflow:hidden;
        border-radius:50%;box-shadow:0 0 0 5px #080e14,0 0 0 7px #506571,0 12px 24px #0008}
      #strip .venux1 {width:186px;border-radius:15%}
      #strip .instinct2::after {content:"";position:absolute;left:81.8%;top:17.6%;
        width:45%;aspect-ratio:1;border-radius:50%;outline:1px solid #aaba67;
        transform:translate(-50%,-50%)}
      #strip canvas {width:100%;height:100%;display:block}
      #strip strong {margin-top:25px;font-size:20px}
      #strip span {font-size:15px; color:var(--mint)}
    """
    )
    page.locator("#strip").screenshot(path="docs/checks/displays.png")
    browser.close()
