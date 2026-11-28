# settings: status_mode=1
# rust-only
# copy: @BUILD@/frame .
# Minimize and restore, move, then drag the grip to the largest and the smallest size.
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
expect editor.widget.0.rect is 1236 28 440 460
tap panel widget.0.minimize
wait 300
expect editor.widget.0.state is minimized
tap panel widget.0.title
wait 300
expect editor.widget.0.state is normal
expect editor.widget.0.status is long|ready|900|4
drag touch 1400 60 500 600 8
wait 500
expect editor.widget.0.rect is 336 568 440 460
drag touch 740 992 1340 1892 8
wait 500
expect editor.widget.0.rect is 336 568 640 720
shot 01-largest
drag touch 940 1252 340 600 8
wait 500
expect editor.widget.0.rect is 336 568 420 420
shot 02-smallest
drag touch 720 952 1320 952 8
wait 500
expect editor.widget.0.rect is 336 568 640 420
shot 03-wide-short
drag touch 940 952 720 1852 8
wait 500
expect editor.widget.0.rect is 336 568 420 720
shot 04-narrow-tall
expect editor.widget.0.error is
