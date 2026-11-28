# settings: status_mode=1
# rust-only
# copy: @BUILD@/stale .
# The pen held over the page keeps Grimoire from redrawing the widget while the session runs out,
# so the screen still shows it running. A pen tap on "Reset" must not act: by then that button is
# "Clear", and would wipe the sessions done.
wait 300
tap 965 95
wait 100
tap 1564 2254
wait 300
tap panel widgets
wait 300
tap panel widgets.@ID@
wait 400
expect editor.widget.0.error is
expect editor.widget.0.status is focus|running|-|2
pen hover 700 1400
wait 16000
expect editor.widget.0.status is focus|running|-|2
shot 01-stale
pentap panel widget.0.hit.3
wait 300
pen leave
wait 500
expect editor.widget.0.status is short|ready|300|3
shot 02-alert
