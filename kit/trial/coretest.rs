    #[test]
    fn taken_past_an_edge_and_made_small_it_is_centered() {
        let mut v = view([1440.0, 960.0], Zoom::Scale(2.0), [648.0, 450.0]);
        v.at = [100.0, 70.0];
        v.pinch([300.0, 200.0], v.scale(), v.at());
        v.pinched(0.1, [300.0, 200.0]);
        near(&v.at(), &[(648.0 - 1440.0 * v.scale()) / 2.0, (450.0 - 960.0 * v.scale()) / 2.0]);
    }
