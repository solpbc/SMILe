# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Network-isolated browser integration checks. Run from the project root."""

import os
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

from web import cases, host, origin

trace = Path("art/input.txt").read_text()
fixture = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><circle id="disk" cx="50" cy="50" r="40" fill="currentColor"/></svg>'


def component(browser):
    p = browser.new_page()
    p.set_default_timeout(6000)
    errors = []
    p.on("pageerror", lambda e: errors.append(str(e)))
    requests = host(p)
    p.evaluate(
        """async (xml)=>{
      const api=await import("./smile.js");
      const create=await api.compile();
      function check(ok){if(!ok) throw Error('Wrong player result')}
      function rejects(fn){try{fn()}catch{return} throw Error("Missing rejection")}
      // Simulate an interruption in a sparse wait without racing wall time.
      const realNow=performance.now.bind(performance)
      let now=0
      performance.now=()=>now
      const timer=new api.Transport(create(xml),document.querySelector("canvas"))
      timer.replace([[1000,"ping",0,0]])
      timer.play()
      now=800;timer.pause()
      check(timer.ms===800)
      now=4000;timer.play()
      now=4050;timer.input("hand",1,37)
      check(timer.events[0][0]===850)
      now=4150;timer.pause()
      check(timer.ms===950 && timer.wake===0)
      timer.play();now=4250;timer.pause()
      check(timer.ms===1050 && timer.wake===-1)
      timer.close()
      performance.now=realNow
      const a=create(xml), b=create(xml)
      const manual=[[1000,"ping","begin"],[1020,"hand","rotate",37]]
      const ring=p=>p.snapshot().find(({row:r})=>r[6]===1&&r[8]===50).row[9]
      check(a.sample(1060,200,200,manual)===-1 && ring(a)===8)
      check(ring(b)===1)
      rejects(()=>a.sample(1090,200,200,[[1070,"ping",0],[1071,"missing",0]]))
      check(ring(a)===8)
      a.sample(1090,200,200,[[1070,"ping",0]])
      check(ring(a)===4)
      rejects(()=>a.sample(0,200,200))
      rejects(()=>create(xml,{mode:"ignore"}))
      rejects(()=>create("a".repeat(65537)))
      a.close(); a.close(); rejects(()=>a.snapshot()); b.close()
      const node=document.createElement('smile-player')
      window.node=node
      node.setAttribute("autoplay","")
      node.setAttribute('src','gauge.svg')
      document.body.prepend(node)
      const c=await node.ready
      check(c.playing&&c.wake===0)
      c.replace([...manual,[1070,"ping",0]])
      c.seek(1060); check(c.wake===-1)
      c.seek(1090); c.seek(0); check(c.wake===0)
      rejects(()=>c.replace(Array(65).fill([1,"ping",0])))
      rejects(()=>c.replace([[1,"ping",0],[0,"ping",0]]))
      check(c.events.length===3)
      c.play()
    }""",
        Path("art/gauge.svg").read_text(),
    )
    p.wait_for_function("node.clock.ms>=1270 && node.clock.wake===0")
    p.evaluate("""async ()=>{
      node.pause()
      const c=node.clock
      const canvas=node.shadowRoot.querySelector('canvas')
      const frame=()=>canvas.toDataURL()
      const final=frame()
      c.seek(0); const start=frame()
      c.seek(1060); const first=frame()
      c.seek(1090); const second=frame()
      c.seek(0); c.seek(1060)
      if(frame()!==first||first===second||start===final) throw Error("Stale seek")
      c.replace(Array(64).fill([0,'hand',1,22]))
      let rejected=false
      try{c.input('hand',1,35)}catch{rejected=true}
      if(!rejected||c.events.length!==64) throw Error("Trace cap")
      c.replace([[0,'hand',1,35],[0,'hand',1,22]])
      const tied=frame()
      c.replace([[0,'hand',1,22]])
      if(frame()!==tied) throw Error('Tie order')
      const error=new Promise(ok=>node.addEventListener('smile-error',ok,{once:true}))
      node.setAttribute('mode','wrong')
      await error
      if(node.clock) throw Error("Invalid component survived")
      node.setAttribute('mode','strict')
      node.setAttribute('src','trail.svg')
      await node.ready
      if(canvas.toDataURL()===start) throw Error('Stale load')
      node.remove()
      if(node.clock) throw Error("Still running")
    }""")
    p.emulate_media(reduced_motion="reduce")
    p.evaluate("""async()=>{
      document.body.append(node)
      await node.ready
      if(node.clock.playing) throw Error("Unexpected autoplay")
      node.removeAttribute("autoplay")
      node.setAttribute("autoplay","")
      if(node.clock.playing) throw Error("Unexpected dynamic autoplay")
      node.remove()
    }""")
    assert not errors and not requests, (errors, requests)
    p.close()


def check_smile(p):
    loc = p.locator
    expect(loc("#result")).to_contain_text("strict passed")
    assert loc("#examples").input_value() == "smile"
    assert loc("#examples option").count() == len(cases) + 1
    svg = Path("art/smile.svg").read_bytes()
    assert loc("#xml").input_value().encode() == svg
    with p.expect_download() as save:
        p.click("#save")
    assert save.value.path().read_bytes() == svg
    poses = [
        loc("#seek").evaluate(
            """(slider, ms) => {
          slider.value = ms
          slider.dispatchEvent(new Event("input"))
          return document.querySelector("#screen").toDataURL()
        }""",
            ms,
        )
        for ms in cases["smile"]
    ]
    assert poses[0] == poses[-1] and poses[0] != poses[1]


def playground(browser):
    p = browser.new_page(
        reduced_motion="reduce", viewport={"width": 375, "height": 850}
    )
    p.set_default_timeout(5000)
    errors = []
    p.on("pageerror", lambda e: errors.append(str(e)))
    requests = host(p)
    p.goto(origin + "index.html#gauge")
    expect(p.locator("#examples")).to_have_value("gauge")
    p.goto(origin + "index.html?fresh")
    p.wait_for_selector("#workspace")
    loc = p.locator

    def pixels():
        return p.evaluate("document.querySelector('#screen').toDataURL()")

    def choose(key):
        p.select_option("#examples", key)

    assert loc("#examples option").count() == len(cases) + 1
    assert loc("#play").inner_text() == "play"
    for w in [320, 375, 1024, 1280]:
        p.set_viewport_size({"width": w, "height": 820})
        assert p.evaluate("document.body.scrollWidth") <= w
    before = pixels()
    p.click("#next")
    assert pixels() != before
    p.click("#back")
    assert pixels() == before
    p.click("#play")
    expect(loc("#time")).not_to_have_text("0.000 s")
    for shape in ["square", "apple", "wear"]:
        p.select_option("#device", shape)
        p.click("#safe")
    p.click("#play")
    assert not errors, errors
    p.select_option("#zoom", "pixel")
    p.select_option("#zoom", "fit")
    choose("current")
    p.click("#compare")
    svg = p.frame_locator("#browser iframe").locator("svg")
    expect(svg).to_have_css("color", "rgb(222, 214, 255)")
    choose("export")
    expect(svg).to_have_attribute("viewBox", "0 0 200 200")
    p.click("#compare")
    choose("linked")
    p.click("#compare")
    p.frame_locator("#browser iframe").locator("svg").wait_for()
    p.click("#compare")
    choose("gauge")
    assert loc("#trace").text_content() == trace
    with p.expect_download() as d:
        p.click("#export")
    assert d.value.path().read_text() == trace
    p.click("#clear")
    p.locator("#inputs select").first.select_option("1")
    loc("#inputs input[type=number]").first.fill("90")
    loc("#inputs input[type=number]").first.press("Tab")
    assert "hand 1 90" in loc("#trace").text_content()
    p.click("#inputs button:first-of-type")
    assert "ping 0 0" in loc("#trace").text_content()
    p.click("#replay")
    expect(loc("#wake")).to_have_text("idle")
    p.set_input_files("#tracefile", Path("art/input.txt"))
    expect(loc("#count")).to_have_text("3 / 64")
    p.click("#sourceTab")
    loc("#xml").fill(fixture)
    expect(loc("#result")).to_contain_text("recorded inputs")
    p.click("#hostTab")
    assert loc("#trace").text_content() == trace
    p.click("#clear")
    p.click("#sourceTab")
    expect(loc("#result")).to_contain_text("strict passed")
    a = pixels()
    loc("#ink").evaluate(
        'el=>{el.value="#ff00ff";el.dispatchEvent(new Event("change"))}'
    )
    assert pixels() != a
    loose = fixture.replace("<circle", "<unsupported/><circle")
    loc("#xml").fill(loose)
    expect(loc("#result")).to_have_class("warn")
    assert loc("#play").is_disabled()
    p.select_option("#mode", "loose")
    assert loc("#play").is_enabled() and "unsupported" in loc("#result").inner_text()
    attack = fixture.replace(
        "<circle",
        '<script>window.bad=1</script><image href="https://example.invalid/"/><circle',
    )
    p.evaluate(
        """xml=>{const dataTransfer=new DataTransfer();
       dataTransfer.items.add(new File([xml],"test.svg",{type:"image/svg+xml"}))
       document.body.dispatchEvent(new DragEvent("drop",{dataTransfer,bubbles:true}))}""",
        attack,
    )
    expect(loc("#play")).to_be_disabled()
    assert loc("#compare").is_disabled() and not p.evaluate("window.bad")
    p.set_input_files("#file", Path("art/export.svg"))
    expect(loc("#result")).to_contain_text("North & east")
    with p.expect_download() as download:
        p.click("#offline")
    path = download.value.path().with_suffix(".html")
    download.value.save_as(path)
    try:
        p.unroute("**/*")
        p.context.set_offline(True)
        p.goto(path.as_uri())
        check_smile(p)
        p.goto(Path("playground.html").resolve().as_uri())
        check_smile(p)
    finally:
        path.unlink()
    assert not errors and not requests, (errors, requests)
    p.close()


if __name__ == "__main__":
    with sync_playwright() as p:
        for typ in [p.chromium, p.firefox, p.webkit]:
            browser = typ.launch(executable_path=os.environ.get(typ.name.upper()))
            print(typ.name, "component", flush=True)
            component(browser)
            print(typ.name, "playground", flush=True)
            playground(browser)
            browser.close()
