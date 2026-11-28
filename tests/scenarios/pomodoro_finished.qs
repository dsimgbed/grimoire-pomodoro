# settings: status_mode=1
# rust-only
# copy: @BUILD@/finished .
# A focus session that ran out while the widget was closed: it is counted and the alert shows.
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
expect editor.widget.0.status is short|ready|300|3
shot 01-alert
tap panel widget.0.hit.1
wait 300
expect editor.widget.0.status is short|running|-|3
shot 02-break-running
