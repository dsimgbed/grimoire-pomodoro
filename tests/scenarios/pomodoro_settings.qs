# settings: status_mode=1
# rust-only
# copy: @BUILD@/settings .
# 50 minute focus counting in seconds: the settings reach the widget, and it redraws by itself
# (the two shots, taken 3 s apart with no tap between, show different times).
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
expect editor.widget.0.status is focus|ready|3000|0
tap panel widget.0.hit.1
wait 1500
shot 01-early
wait 3000
shot 02-later
