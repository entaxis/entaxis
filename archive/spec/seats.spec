systems 2

system Seats {
    params { capacity: Int = 3; }
    state { booked: Int = 0; }
    let available = params.capacity - state.booked;

    operation reserve(count: Int) {
        require count > 0 else invalid;
        require count <= let.available else full;
        update { booked: state.booked + count };
    }

    operation cancel(count: Int) {
        require count > 0 && count <= state.booked else invalid;
        update { booked: state.booked - count };
    }

    scenario matinee {
        step reserve(count: 2) expect { let.available == 1; };
        step cancel(count: 1) expect { let.available == 2; };
        step reserve(count: 2) expect { let.available == 0; };
    }
}
