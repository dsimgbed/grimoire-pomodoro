# settings: status_mode=1
# rust-only
# copy: @BUILD@/fresh .
# Open the widget, then start, pause, close and reopen, resume, skip, rewind and clear.
wait 300
tap 965 95
wait 100
tap 1564 2254
wait 300
expect screen is editor
tap panel widgets
wait 300
tap panel widgets.@ID@
wait 400
expect editor.widgets is 1 @ID@
expect editor.widget.0.error is
expect editor.widget.0.status is focus|ready|1500|0
shot 01-ready
tap panel widget.0.hit.1
wait 300
expect editor.widget.0.status is focus|running|-|0
shot 02-running
tap panel widget.0.hit.1
wait 300
shot 03-paused
tap panel widget.0.close
wait 300
expect editor.widgets is 0
tap panel widgets
wait 300
tap panel widgets.@ID@
wait 400
# the paused timer came back from the saved state
shot 04-reopened
tap panel widget.0.hit.1
wait 300
expect editor.widget.0.status is focus|running|-|0
tap panel widget.0.hit.2
wait 300
expect editor.widget.0.status is short|ready|300|0
shot 05-skipped
tap panel widget.0.hit.1
wait 300
tap panel widget.0.hit.3
wait 300
expect editor.widget.0.status is short|ready|300|0
tap panel widget.0.hit.3
wait 300
expect editor.widget.0.status is focus|ready|1500|0
expect editor.widget.0.error is
