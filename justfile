flash name:
    @cargo run --release --bin "{{ name }}"

# Tail the serial with defmt formatting
watch name path='/dev/ttyACM0':
    @defmt-print -e "target/thumbv6m-none-eabi/release/{{ name }}" serial --path "{{ path }}" --dtr

# Wait until the board appears and is setup on USB serial
wait path='/dev/ttyACM0':
    @while [ ! -r "{{ path }}" ] || [ ! -w "{{ path }}" ]; do sleep 0.001;done

# Flash and wait for the board to come up on serial
run name='rp2040-aoc' path='/dev/ttyACM0': (flash name) (wait path) (watch name path)
