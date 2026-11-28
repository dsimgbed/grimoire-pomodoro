# settings: status_mode=1
# rust-only
# copy: @BUILD@/long .
# The fourth session earns the long break; a tap beside the buttons dismisses the alert.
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
expect editor.widget.0.status is long|ready|900|4
shot 01-long-alert
tap panel widget.0.body
wait 300
expect editor.widget.0.status is long|ready|900|4
shot 02-seen
tap panel widget.0.hit.2
wait 300
expect editor.widget.0.status is focus|ready|1500|4
