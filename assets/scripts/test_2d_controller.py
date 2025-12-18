@start
def on_start():
    print(f"Initial Speed: {get_move_speed()}")
    print(f"Initial Jump: {get_jump_force()}")
    print(f"Is Grounded: {is_grounded()}")

@update
def on_update():
    pass

@keypressed("e")
def increase_speed():
    current = get_move_speed()
    new_speed = current + 50.0
    set_move_speed(new_speed)
    print(f"Speed increased to: {new_speed}")

@keypressed("r")
def set_run_anim():
    print("Forcing animation to Run")
    set_anim_state("Run")

@keypressed("i")
def set_idle_anim():
    print("Forcing animation to Idle")
    set_anim_state("Idle")
